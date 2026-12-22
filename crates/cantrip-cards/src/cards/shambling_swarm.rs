use cantrip_api::*;
use cantrip_mechanics::{counters_divided, delayed, targets, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// "Distribute three -1/-1 counters among one, two, or three target creatures" (CR 122.1, 601.2d): the shares are fixed as the
/// ability is put on the stack, each target at least one, and put on the targets still legal (CR 608.2b). "For each -1/-1 counter
/// you put on a creature this way" counts what was really put on it, more than its share if they are doubled and none if it can't
/// have them (CR 614.1a), so one delayed ability (CR 603.7) carries each creature once for each counter it got.
fn distribute_three_minus_one_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let had: Vec<(ObjectId, i32)> = (0..item.target_count as usize)
        .filter_map(|slot| targets::object(g, item, slot))
        .map(|creature| (creature, g.obj(creature).counters(CounterKind::MinusOne)))
        .collect();
    counters_divided(g, item, CounterKind::MinusOne);
    let mut put: Vec<ObjectId> = Vec::new();
    for (creature, before) in had {
        for _ in before..g.obj(creature).counters(CounterKind::MinusOne) {
            put.push(creature);
        }
    }
    if !put.is_empty() {
        delayed::at_next_end_step_about(g, item, 0, &put);
    }
    Ok(())
}

/// "Remove a -1/-1 counter from that creature" for each counter put (CR 603.7c): one off each creature for each time the delayed
/// ability carries it. A creature that has left the battlefield (CR 400.7) or has none left by now loses nothing.
fn remove_a_minus_one_counter_for_each_put(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    for creature in g.event_objects(item).to_vec() {
        g.remove_counters(creature, CounterKind::MinusOne, 1);
    }
    Ok(())
}

/// Shambling Swarm: its dies ability distributes the counters, and the delayed ability it sets up takes them off again at the
/// beginning of the next end step, whoever's turn that is in (CR 603.7).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        distribute_three_minus_one_counters,
        "When this creature dies, distribute three -1/-1 counters among one, two, or three target creatures. For each -1/-1 counter you put on a creature this way, remove a -1/-1 counter from that creature at the beginning of the next end step.",
    )
    .targets(&[targets::CREATURE.between(1, 3)])
    .divide(Divide { total: 3, reads: None })],
    delayed: &[delayed_trigger(
        remove_a_minus_one_counter_for_each_put,
        "For each -1/-1 counter you put on a creature this way, remove a -1/-1 counter from that creature at the beginning of the next end step.",
    )],
    ..oracle::SHAMBLING_SWARM
};
