use cantrip_api::*;
use cantrip_mechanics::{counters_divided, history, targets, triggers};
use cantrip_oracle as oracle;

/// "That many": all the life its controller has gained over the turn, whatever they lost (the ruling), read as the ability is put on
/// the stack (CR 601.2d, 603.3d): life gained after that changes nothing.
fn life_you_gained_this_turn(q: &dyn Query, asker: &Asker, _: u32) -> u32 {
    q.history().life_gained(asker.controller)
}

/// Each target still legal gets the counters distributed to it, all put on at once (CR 608.2b, 122.1).
fn distribute_the_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    counters_divided(g, item, CounterKind::PlusOne);
    Ok(())
}

/// Lifelink is a core keyword.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_END_STEP,
        distribute_the_counters,
        "At the beginning of each end step, if you gained life this turn, distribute up to that many +1/+1 counters among any number of other target creatures.",
    )
    .condition(history::you_gained_life_this_turn)
    .targets(&[TargetSpec { min: 0, max: TargetSpec::ANY_NUMBER, ..targets::OTHER_CREATURE }])
    .divide_up_to(Divide { total: TargetSpec::COUNTED, reads: Some(life_you_gained_this_turn) })],
    ..oracle::LATHIEL_THE_BOUNTEOUS_DAWN
};
