use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, discard_chosen, typecycling};
use cantrip_oracle as oracle;

/// "Draw cards equal to the number of cards in your hand, then discard a card for each card drawn this way." The count is the hand as
/// the spell resolves, before anything is drawn (CR 608.2c). The discards are as many as were really drawn, a replaced draw not
/// counted (CR 614.6), and any cards of the hand may be chosen (CR 701.9).
fn draw_then_discard_as_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let count = count_u32(cards_in_hand(g, you));
    let before = g.history().drawn(you);
    g.draw(you, count);
    let drawn = g.history().drawn(you) - before;
    discard_chosen(g, you, item.object, count_u32(drawn))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], draw_then_discard_as_many),
    abilities: &[typecycling::basic_landcycling(
        mana("{2}"),
        "Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)",
    )],
    ..oracle::ANCIENT_EXCAVATION
};
