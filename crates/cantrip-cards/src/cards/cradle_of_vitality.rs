use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

static PAY_FOR_COUNTERS: Question =
    Question::new("LifeCounters", "pay {cost} to put a +1/+1 counter on the target creature for each 1 life you gained?", "", "Pay {cost}", "Don't pay");

/// "Whenever you gain life, you may pay {1}{W}. If you do, put a +1/+1 counter on target creature for each 1 life you gained." (CR
/// 119.3, 603.2, 118.12) The target is chosen when the trigger goes on the stack; the controller is asked as it resolves, and the
/// counters are the life gained in that event (`data[0]`, as the trigger fires). A target that has left the battlefield by then
/// gets nothing (CR 608.2b).
fn pay_for_counters_on_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}{W}"), &PAY_FOR_COUNTERS)? {
        g.add_counters(creature, CounterKind::PlusOne, item.data[0] as i32);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_GAIN_LIFE,
        pay_for_counters_on_target,
        "Whenever you gain life, you may pay {1}{W}. If you do, put a +1/+1 counter on target creature for each 1 life you gained.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::CRADLE_OF_VITALITY
};
