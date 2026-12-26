use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on it and a +1/+1 counter on this creature" (CR 122.1): both placed together, on the permanent that was
/// turned up and on the source; either one that has left the battlefield by now is a new object (CR 400.7, 608.2b) and gets
/// none. When the permanent turned up is the source it gets both.
fn counter_on_it_and_on_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut puts = Vec::new();
    if let Some(permanent) = item.subject.object().filter(|&p| targets::permanent(g, p)) {
        puts.push((permanent, CounterKind::PlusOne, 1));
    }
    if targets::permanent(g, item.object) {
        puts.push((item.object, CounterKind::PlusOne, 1));
    }
    g.add_counters_together(&puts);
    Ok(())
}

/// A permanent that is turned face up was face down, so the shared trigger asks no more. This creature itself counts if it was face down.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::TURNED_FACE_UP, triggers::permanent_you_control_turned_face_up),
        counter_on_it_and_on_this,
        "Whenever a face-down permanent you control is turned face up, put a +1/+1 counter on it and a +1/+1 counter on this creature.",
    )],
    ..oracle::SUMALA_SENTRY
};
