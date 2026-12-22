//! Time travel (CR 701.56a): "For each suspended card you own and each permanent you control with a time counter on it, you may
//! add or remove a time counter." Time Beetle, Wibbly-wobbly, Timey-wimey and The Tenth Doctor print it.
//!
//! The player chooses for every such object - a time counter put on it, one removed from it, or neither - and then all of it is
//! done at once: asked as two choices of any number of them, those that get a counter and then, of the rest, those that lose
//! one. Which objects there are is read once, before anything changes; a permanent need not have suspend or vanishing, and only
//! a time counter on it matters.

use crate::suspend::is_suspended;
use cantrip_api::*;

/// The objects `player` may add a time counter to or remove one from as they time travel (CR 701.56a): their permanents with a
/// time counter on them, in battlefield order, then the suspended cards they own.
fn travellers(g: &dyn Query, player: PlayerId) -> Vec<ObjectId> {
    let permanents = g.permanents_of(player).into_iter().filter(|&id| g.obj(id).counters(CounterKind::Time) > 0);
    let suspended = g.state().zone(Zone::exile(player)).iter().copied().filter(|&id| is_suspended(g, id));
    permanents.chain(suspended).collect()
}

/// Any number of `candidates`, chosen as time travel resolves (CR 608.2d).
fn choose_any(g: &mut dyn Game, item: &StackItem, candidates: &[ObjectId], label: &'static str) -> Result<Vec<ObjectId>, Suspend> {
    if candidates.is_empty() {
        return Ok(Vec::new());
    }
    let ask = RequestKind::ChooseTarget {
        source: item.object,
        purpose: Purpose::Choose,
        candidates: candidates.iter().map(|&id| Target::Object(id)).collect(),
        optional: true,
        least: 0,
        count: count_u32(candidates.len()),
        any_number: true,
        label,
        slot_player: None,
        together: None,
        replacing: None,
        ability: None,
    };
    Ok(match g.ask(item.controller, ask)? {
        Answer::Targets(chosen) => chosen.into_iter().filter_map(Target::object).collect(),
        _ => Vec::new(),
    })
}

/// "Time travel" (CR 701.56a), as an effect on its own.
pub fn time_travel(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let objects = travellers(g, item.controller);
    let adding = choose_any(g, item, &objects, "Time travel: choose what to put a time counter on.")?;
    let rest: Vec<ObjectId> = objects.into_iter().filter(|id| !adding.contains(id)).collect();
    let removing = choose_any(g, item, &rest, "Time travel: choose what to remove a time counter from.")?;
    instruction(g, |g| {
        g.add_counters_together(&adding.iter().map(|&id| (id, CounterKind::Time, 1)).collect::<Vec<_>>());
        for &id in &removing {
            g.remove_counters(id, CounterKind::Time, 1);
        }
    });
    Ok(())
}

/// "Time travel, then time travel" (`N` 2) and "time travel three times" (`N` 3): one after another, each choosing among the
/// objects as the one before left them (CR 608.2c). The Parting of the Ways and The Tenth Doctor print them.
pub fn time_travel_times<const N: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    for _ in 0..N {
        time_travel(g, item)?;
        g.end_sentence();
    }
    Ok(())
}
