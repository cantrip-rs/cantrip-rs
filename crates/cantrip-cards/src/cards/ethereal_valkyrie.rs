use cantrip_api::*;
use cantrip_mechanics::{choose, foretell, select, triggers};
use cantrip_oracle as oracle;

/// "Draw a card, then exile a card from your hand face down. It becomes foretold. Its foretell cost is its mana cost reduced by
/// {2}" (CR 406.3, 702.143d): the card exiled may be the one drawn, or a land, which its owner then can't play.
fn draw_then_foretell_a_card_from_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.draw(you, 1);
    let hand = g.state().zone(Zone::hand(you)).to_vec();
    let chosen = choose::select(g, you, item.object, Purpose::Exile, hand, select::CARD)?;
    for exiled in g.exile_face_down(&chosen, None) {
        foretell::become_foretold_for_mana_cost_less(g, exiled, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_ATTACKS,
        draw_then_foretell_a_card_from_hand,
        "Whenever this creature enters or attacks, draw a card, then exile a card from your hand face down. It becomes foretold. Its foretell cost is its mana cost reduced by {2}.",
    )],
    ..oracle::ETHEREAL_VALKYRIE
};
