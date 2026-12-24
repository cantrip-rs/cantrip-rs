use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "That creature's controller loses 1 life and you gain 1 life" (CR 119.3, 608.2c): the creature's controller as the ability
/// resolves, or its last one if it has gone (CR 608.2h). The gain does not depend on the loss.
fn its_controller_loses_1_life_and_you_gain_1(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::subjects_controller_loses_life::<1>(g, item)?;
    g.gain_life(item.controller, 1);
    Ok(())
}

/// "Whenever a creature attacks you or a planeswalker you control, that creature's controller loses 1 life and you gain 1 life."
/// Each attacking creature is its own trigger.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::creature_attacks_you_or_a_planeswalker_you_control),
        its_controller_loses_1_life_and_you_gain_1,
        "Whenever a creature attacks you or a planeswalker you control, that creature's controller loses 1 life and you gain 1 life.",
    )],
    ..oracle::REVENGE_OF_RAVENS
};
