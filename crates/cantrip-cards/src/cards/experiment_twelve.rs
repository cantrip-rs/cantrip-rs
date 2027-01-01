use cantrip_api::*;
use cantrip_mechanics::{disguise, triggers};
use cantrip_oracle as oracle;

/// "Put +1/+1 counters on that creature equal to its power" (CR 122.1a, 107.1b): the creature turned face up, at the power it
/// has as the ability resolves; a negative power is none. One that has left the battlefield is a new object (CR 400.7).
fn counters_equal_to_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    if g.is_on_battlefield(creature) {
        let power = g.chars(creature).power.unwrap_or(0).max(0);
        g.add_counters(creature, CounterKind::PlusOne, power);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::TURNED_FACE_UP, triggers::this_or_another_creature_you_control_turned_face_up),
        counters_equal_to_its_power,
        "Whenever this creature or another creature you control is turned face up, put +1/+1 counters on that creature equal to its power.",
    )],
    ways: &[disguise::way(Cost::mana(mana("{4}{G}")), "Disguise {4}{G}")],
    ..oracle::EXPERIMENT_TWELVE
};
