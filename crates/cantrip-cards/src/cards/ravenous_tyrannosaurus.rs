use cantrip_api::*;
use cantrip_mechanics::{devour, excess, fight, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, it deals damage equal to its power to up to one other target creature. Excess damage is dealt to
/// that creature's controller instead" (CR 120.4a, 608.2h): the power is read as the trigger resolves, and the excess goes to the
/// creature's controller in the same damage event. An illegal or unchosen target is dealt none.
fn power_damage_with_excess(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let power = fight::damage_equal_to_power(g, item.object);
    excess::damage_with_excess_to_its_controller(g, item.object, creature, power);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(devour::creatures::<3>),
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        power_damage_with_excess,
        "Whenever this creature attacks, it deals damage equal to its power to up to one other target creature. Excess damage is dealt to that creature's controller instead.",
    )
    .targets(&[targets::OTHER_CREATURE.optional()])],
    ..oracle::RAVENOUS_TYRANNOSAURUS
};
