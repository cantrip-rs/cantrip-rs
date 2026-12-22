use cantrip_api::*;
use cantrip_mechanics::effects::{self, ask_may};
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::{THIS_DIES, THIS_ENTERS};
use cantrip_oracle as oracle;

/// "You may put a -1/-1 counter on target creature for each -1/-1 counter on this creature" (CR 603.10a, 608.2d): the target is chosen
/// as the trigger goes on the stack; the choice is made as it resolves. The count is the -1/-1 counters it had as it last was (CR
/// 608.2h), and nothing is asked when there were none.
fn may_put_a_minus_one_counter_for_each_on_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = g.obj(item.object).counters(CounterKind::MinusOne);
    if targets::object(g, item, 0).is_none() || n == 0 {
        return Ok(());
    }
    if ask_may(g, item.controller, item.object, Purpose::PutCounters(CounterKind::MinusOne, u8::try_from(n).unwrap_or(u8::MAX)))? {
        return effects::put_its_counters_of_kind_on_target::<{ CounterKind::MinusOne as usize }>(g, item);
    }
    Ok(())
}

/// Soulstinger: "When this creature enters, put two -1/-1 counters on target creature you control" (CR 122.1a), and "When this creature
/// dies, you may put a -1/-1 counter on target creature for each -1/-1 counter on this creature" (CR 603.10a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            effects::minus_one_counters_on_target::<2>,
            "When this creature enters, put two -1/-1 counters on target creature you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
        triggered(
            THIS_DIES,
            may_put_a_minus_one_counter_for_each_on_this,
            "When this creature dies, you may put a -1/-1 counter on target creature for each -1/-1 counter on this creature.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::SOULSTINGER
};
