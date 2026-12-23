use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Draw a card if you control a creature with a +1/+1 counter on it" (CR 608.2h): no intervening
/// "if", so it is asked only as this ability resolves (CR 603.4); the Chronicler itself may be the creature.
fn draw_if_you_control_a_creature_with_a_plus_one_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::creatures_you_control_with_plus_one_counters(g, item.controller).is_empty() {
        g.draw(item.controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        draw_if_you_control_a_creature_with_a_plus_one_counter,
        "When this creature enters, draw a card if you control a creature with a +1/+1 counter on it.",
    )],
    ..oracle::CHRONICLER_OF_HEROES
};
