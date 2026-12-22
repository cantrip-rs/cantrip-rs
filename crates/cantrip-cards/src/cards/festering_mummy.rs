use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

/// "You may put a -1/-1 counter on target creature" (CR 603.3d, 608.2d): the target is chosen as the trigger goes on the stack, and
/// the choice whether to put the counter is made as it resolves, by the controller. Nothing is asked if the target is gone (CR 608.2b).
fn may_put_a_minus_one_counter_on_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    if ask_may(g, item.controller, item.object, Purpose::PutCounters(CounterKind::MinusOne, 1))? {
        g.add_counters(creature, CounterKind::MinusOne, 1);
    }
    Ok(())
}

/// Festering Mummy: "When this creature dies, you may put a -1/-1 counter on target creature" (CR 603.10a).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        may_put_a_minus_one_counter_on_target,
        "When this creature dies, you may put a -1/-1 counter on target creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::FESTERING_MUMMY
};
