use cantrip_api::*;
use cantrip_mechanics::{effects, monstrosity, triggers};
use cantrip_oracle as oracle;

/// "When this creature becomes monstrous, it deals 2 damage to each opponent and each creature they control" (CR 120.3): the
/// helper finds the opponents and their creatures as the trigger resolves, then deals the damage in one step.
fn two_damage_to_each_opponent_and_their_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_opponent_and_each_creature_they_control(g, item, 2);
    Ok(())
}

const MONSTROSITY: &str = "{5}{R}{R}: Monstrosity 1. (If this creature isn't monstrous, put a +1/+1 counter on it and it becomes monstrous.)";
const TRIGGER: &str = "When this creature becomes monstrous, it deals 2 damage to each opponent and each creature they control.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{5}{R}{R}"), monstrosity::monstrosity_of_this::<1>, MONSTROSITY),
        triggered(triggers::THIS_BECOMES_MONSTROUS, two_damage_to_each_opponent_and_their_creatures, TRIGGER),
    ],
    ..oracle::WILDFIRE_CERBERUS
};
