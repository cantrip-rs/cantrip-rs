use cantrip_api::*;
use cantrip_mechanics::{effects, mutate};
use cantrip_oracle as oracle;

/// "Whenever this creature mutates, other creatures you control get +X/+X until end of turn, where X is the number of times this
/// creature has mutated" (CR 611.2a): the boost is set once, on resolution, and lasts until the cleanup step.
fn pump_others_by_times_mutated(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = mutate::times_mutated(&*g, item.object) as i32;
    effects::pump_other_creatures_you_control(g, item, x, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[mutate::way(mana("{2}{W}"), "Mutate {2}{W}")],
    abilities: &[triggered(mutate::THIS_MUTATES, pump_others_by_times_mutated, "Whenever this creature mutates, other creatures you control get +X/+X until end of turn, where X is the number of times this creature has mutated.")],
    ..oracle::HUNTMASTER_LIGER
};
