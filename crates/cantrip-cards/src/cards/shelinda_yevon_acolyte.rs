use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on that creature if its power is less than Shelinda's power. Otherwise, put a +1/+1 counter on
/// Shelinda." (CR 608.2c, 608.2h): the powers are compared once, as the ability resolves, each as it last was on the battlefield
/// if the creature has left. The counter meant for one that has left is put on nothing.
fn counter_on_the_smaller_or_on_shelinda(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    if targets::power_or_last_known(g, creature) < targets::power_or_last_known(g, item.object) {
        if targets::permanent(g, creature) {
            g.add_counters(creature, CounterKind::PlusOne, 1);
        }
        return Ok(());
    }
    effects::plus_one_counter_on_this(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_CREATURE_YOU_CONTROL_ENTERS,
        counter_on_the_smaller_or_on_shelinda,
        "Whenever another creature you control enters, put a +1/+1 counter on that creature if its power is less than Shelinda's power. Otherwise, put a +1/+1 counter on Shelinda.",
    )],
    ..oracle::SHELINDA_YEVON_ACOLYTE
};
