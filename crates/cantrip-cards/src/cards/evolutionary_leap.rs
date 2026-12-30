use cantrip_api::*;
use cantrip_mechanics::{library, targets::filters};
use cantrip_oracle as oracle;

/// "Reveal cards from the top of your library until you reveal a creature card. Put that card into your hand and the rest on
/// the bottom of your library in a random order" (CR 701.20): a library with no creature card is revealed whole and put back
/// in a random order (the ruling).
fn leap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::reveal_until_to_hand_rest_to_bottom(g, item.controller, &|q, card| q.chars(card).is(CardType::Creature));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{G}").and(sacrifice(1, filters::creature)),
        leap,
        "{G}, Sacrifice a creature: Reveal cards from the top of your library until you reveal a creature card. Put that card into your hand and the rest on the bottom of your library in a random order.",
    )],
    ..oracle::EVOLUTIONARY_LEAP
};
