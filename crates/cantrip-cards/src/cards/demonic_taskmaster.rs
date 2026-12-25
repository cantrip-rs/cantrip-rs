use cantrip_api::*;
use cantrip_mechanics::{effects, select, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "Sacrifice a creature other than this creature" (CR 701.21a): its controller chooses among the other creatures they control, and
/// is not asked with one or none. With none, the instruction is impossible and nothing happens (CR 101.3).
fn sacrifice_a_creature_other_than_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_sacrifice(g, item.controller, item.object, select::another_creature_permanents(select::as_many_as_can(1))).map(drop)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        sacrifice_a_creature_other_than_this,
        "At the beginning of your upkeep, sacrifice a creature other than this creature.",
    )],
    ..oracle::DEMONIC_TASKMASTER
};
