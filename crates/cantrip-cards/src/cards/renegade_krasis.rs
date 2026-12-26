use cantrip_api::*;
use cantrip_mechanics::{effects, evolve};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on each other creature you control with a +1/+1 counter on it" (CR 608.2h, 122.1): the creatures that have
/// one as the ability resolves, all at once.
fn counter_on_each_other_creature_with_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut others = effects::creatures_you_control_with_plus_one_counters(g, item.controller);
    others.retain(|&id| id != item.object);
    effects::counters_on_each(g, &others, CounterKind::PlusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        evolve::EVOLVE,
        triggered(
            evolve::THIS_EVOLVES,
            counter_on_each_other_creature_with_one,
            "Whenever this creature evolves, put a +1/+1 counter on each other creature you control with a +1/+1 counter on it.",
        ),
    ],
    ..oracle::RENEGADE_KRASIS
};
