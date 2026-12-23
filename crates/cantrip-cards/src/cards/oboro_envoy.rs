use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, pump, targets::{self, filters}};
use cantrip_oracle as oracle;

/// "{2}, Return a land you control to its owner's hand: Target creature gets -X/-0 until end of turn, where X is the number of
/// cards in your hand." The land returned as the cost is paid is in the hand, so it counts; X is counted as the ability resolves
/// (CR 608.2h). With the target illegal nothing happens (CR 608.2b).
fn target_creature_gets_minus_x_0_for_cards_in_your_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = cards_in_hand(g, item.controller) as i32;
    pump(g, item.object, creature, -x, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}").and(return_to_hand(1, filters::land)),
        target_creature_gets_minus_x_0_for_cards_in_your_hand,
        "{2}, Return a land you control to its owner's hand: Target creature gets -X/-0 until end of turn, where X is the number of cards in your hand.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::OBORO_ENVOY
};
