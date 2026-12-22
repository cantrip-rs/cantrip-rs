use cantrip_api::*;
use cantrip_mechanics::{choose, same_name, select};
use cantrip_oracle as oracle;

/// "Reveal a card in your hand, then put that card onto the battlefield if it has the same name as a permanent" (CR 701.20,
/// 201.2a): the reveal is not optional, whichever card is chosen, and an empty hand reveals nothing (CR 609.3). Any player's
/// permanent counts. The card is put there, not played or cast, so a land enters without a land drop (CR 305.4).
fn reveal_and_match(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let hand = g.state().zone(Zone::hand(you)).to_vec();
    let chosen = choose::select(g, you, item.object, Purpose::Reveal, hand, Selection::new(select::exactly(1)))?;
    let Some(&card) = chosen.first() else { return Ok(()) };
    g.reveal(you, &[card]);
    if g.state().battlefield().iter().any(|&permanent| same_name(&*g, card, permanent)) {
        g.put_onto_battlefield(card, you, false)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], reveal_and_match), ..oracle::RETRACED_IMAGE };
