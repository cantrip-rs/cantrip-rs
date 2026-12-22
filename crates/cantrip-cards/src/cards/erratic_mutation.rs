use cantrip_api::*;
use cantrip_mechanics::library::{ask_library_order, reveal_until};
use cantrip_mechanics::{pump, targets};
use cantrip_oracle as oracle;

/// "Choose target creature. Reveal cards from the top of your library until you reveal a nonland card. That creature gets +X/-X
/// until end of turn, where X is that card's mana value. Put all cards revealed this way on the bottom of your library in any
/// order." The cards are revealed down to the first nonland card, or the whole library when it holds none (CR 701.20a, 401.4):
/// then no card gives X and the creature is unchanged. X is read from that card as the spell resolves (CR 608.2h). The revealed
/// cards all go to the bottom, the order chosen by the player (CR 401.4); with a single card there is no choice to ask.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    // The first nonland card revealed; the cards revealed before it (all lands) are the rest.
    let (found, rest) = reveal_until(g, you, &|q, c| !q.chars(c).is(CardType::Land));
    if let Some(card) = found {
        let x = g.mana_value(card) as i32;
        pump(g, item.object, creature, x, -x);
    }
    g.end_sentence();
    let mut revealed = rest;
    revealed.extend(found);
    let bottom = ask_library_order(g, you, item.object, &revealed, DestinationKind::LibraryBottom)?;
    g.arrange_library(you, &[], &bottom);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    ..oracle::ERRATIC_MUTATION
};
