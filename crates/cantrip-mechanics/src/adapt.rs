//! Adapt N (CR 701.46a): "If this permanent has no +1/+1 counters on it, put N +1/+1 counters on it." Emperor of Bones
//! has "{1}{B}: Adapt 2".

use cantrip_api::*;

/// Adapt `n` the permanent `this`, if it is still the permanent on the battlefield that has no +1/+1 counters, or adapts as though it
/// had none this time (`next_time_as_though_no_counters`, used up by it either way).
pub fn adapt(g: &mut dyn Game, this: ObjectId, n: i32) {
    if !g.is_on_battlefield(this) || g.obj(this).became.is_some() {
        return;
    }
    let as_though_none = g.begin_to_adapt(this);
    if as_though_none || g.obj(this).counters(CounterKind::PlusOne) == 0 {
        g.add_counters(this, CounterKind::PlusOne, n);
    }
}

/// "The next time `creature` adapts this turn, it adapts as though it had no +1/+1 counters on it" (CR 611.2a, 701.46a), from
/// `source`: it adds and removes no counters itself, and the next time the creature adapts uses it up, whether or not it had
/// counters then. Two of them are both about that same next time. Biomancer's Familiar prints it.
pub fn next_time_as_though_no_counters(g: &mut dyn Game, source: ObjectId, creature: ObjectId) {
    g.add_effect(source, creature, EffectKind::AdaptsAsThoughNoCounters, Duration::EndOfTurn);
}

/// "Adapt `N`" as an ability's whole effect (CR 701.46a): the permanent the ability is on adapts. Emperor of Bones and Hydra
/// Trainer (2) and Incubation Druid (3) print it.
pub fn adapt_this<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    adapt(g, item.object, N);
    Ok(())
}
