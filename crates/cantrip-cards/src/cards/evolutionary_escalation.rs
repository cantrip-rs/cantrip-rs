use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, put three +1/+1 counters on target creature you control and three +1/+1 counters on target
/// creature an opponent controls." The two targets are chosen as the trigger goes on the stack; as it resolves each target that is
/// still legal gets its three counters, and the other target still does (CR 608.2b). Both targets' counters are put in one
/// `add_counters_together` step.
fn three_counters_on_each_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let puts: Vec<(ObjectId, CounterKind, i32)> =
        [targets::object(g, item, 0), targets::object(g, item, 1)].into_iter().flatten().map(|creature| (creature, CounterKind::PlusOne, 3)).collect();
    g.add_counters_together(&puts);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        three_counters_on_each_target,
        "At the beginning of your upkeep, put three +1/+1 counters on target creature you control and three +1/+1 counters on target creature an opponent controls.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::EVOLUTIONARY_ESCALATION
};
