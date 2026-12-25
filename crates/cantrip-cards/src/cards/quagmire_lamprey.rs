use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Put a -1/-1 counter on that creature" (CR 122.1): the blocking creature; nothing once it has left the
/// battlefield, as it is another object then (CR 400.7).
fn minus_one_counter_on_that_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = item.subject.object() {
        g.add_counters(creature, CounterKind::MinusOne, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, triggers::becomes_blocked_by_a_creature),
        minus_one_counter_on_that_creature,
        "Whenever this creature becomes blocked by a creature, put a -1/-1 counter on that creature.",
    )],
    ..oracle::QUAGMIRE_LAMPREY
};
