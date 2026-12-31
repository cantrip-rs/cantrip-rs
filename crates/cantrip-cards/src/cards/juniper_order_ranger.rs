use cantrip_api::*;
use cantrip_mechanics::triggers::ANOTHER_CREATURE_YOU_CONTROL_ENTERS;
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on that creature and a +1/+1 counter on this creature" (CR 122.1, 608.2c): one instruction, so one
/// simultaneous placement (`add_counters_together`). "That creature" is the entering creature, the trigger's subject.
fn counter_on_that_creature_and_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(entered) = item.subject else { return Ok(()) };
    g.add_counters_together(&[(entered, CounterKind::PlusOne, 1), (item.object, CounterKind::PlusOne, 1)]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        ANOTHER_CREATURE_YOU_CONTROL_ENTERS,
        counter_on_that_creature_and_this,
        "Whenever another creature you control enters, put a +1/+1 counter on that creature and a +1/+1 counter on this creature.",
    )],
    ..oracle::JUNIPER_ORDER_RANGER
};
