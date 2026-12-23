use cantrip_api::*;
use cantrip_mechanics::{fight, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Target creature an opponent controls deals damage equal to its power to that player" (CR 120.3, 608.2b, 608.2h): the creature
/// is the source, and "that player" is its controller as the ability resolves. If the creature is gone by then, the ability does
/// not resolve (CR 608.2b); a creature with no power deals no damage (CR 120.8).
fn target_creature_deals_damage_equal_to_its_power_to_its_controller(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let player = g.controller(creature);
    let amount = fight::damage_equal_to_power(g, creature);
    g.damage(creature, Target::Player(player), amount);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        target_creature_deals_damage_equal_to_its_power_to_its_controller,
        "When Dong Zhou enters, target creature an opponent controls deals damage equal to its power to that player.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::DONG_ZHOU_THE_TYRANT
};
