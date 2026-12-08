use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever a permanent you control leaves the battlefield, if it had counters on it" (CR 603.6c, 603.10a, 603.4): looked back
/// on, so the permanent is judged as it last was on the battlefield - under the controller it last had, with counters of any
/// kind, wherever it went. Each permanent is its own event, so permanents leaving together trigger once each, and this
/// enchantment leaving with them still sees them. The trigger is about that permanent, whose counters are put on the target.
fn permanent_with_counters_leaves(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, .. }
            if from.is(ZoneKind::Battlefield) && q.obj(*old).controller == me.controller && q.obj(*old).has_counters() =>
        {
            Fired::about(Target::Object(*old))
        }
        _ => None,
    }
}

/// "A second target permanent you control" (CR 115.1): a permanent you control that the first target did not choose - the two
/// targets must be different permanents (Daghatar the Adamant's ruling for the same wording, 2014-11-24; CR 115.3 alone would
/// let one object be chosen for both instances of "target").
fn second_permanent_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::permanent_you_control_filter(q, asker, t) && !q.chosen_targets().contains(&t)
}

/// "Move any number of counters from target permanent you control onto a second target permanent you control" (CR 122.5,
/// 608.2d): the controller chooses as the ability resolves which of the counters on the first, of any kinds and how many of
/// each, from none to all of them, and each is removed from it and put onto the second, together by one instruction
/// (`Game::move_counters_together`): a kind the second can't have put on it stays where it was. If either target is illegal by
/// now, no counter is moved (CR 608.2b, 122.5), and nothing is asked of a permanent with no counters.
fn move_any_number_of_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(from), Some(onto)) = (targets::object(g, item, 0), targets::object(g, item, 1)) else { return Ok(()) };
    let pools: Vec<CounterPool> = CounterKind::ALL
        .into_iter()
        .filter_map(|kind| {
            let count = g.obj(from).counters(kind);
            (count > 0).then_some(CounterPool { object: from, kind, count: count as u32 })
        })
        .collect();
    if pools.is_empty() {
        return Ok(());
    }
    let total = pools.iter().map(|pool| pool.count).sum();
    // The core has checked the answer against the question: it is the counters chosen, which are moved onto the second target
    // rather than removed, as the question says (`onto`).
    let Answer::Counters(chosen) = g.ask(item.controller, RequestKind::RemoveCounters { source: item.object, pools, total, up_to: true, onto: Some(onto) })? else { return Ok(()) };
    let moves: Vec<_> = chosen.into_iter().map(|(object, kind, n)| (object, onto, kind, n as i32)).collect();
    g.move_counters_together(&moves);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, permanent_with_counters_leaves),
            // "Put those counters on target permanent you control" (CR 122.8): put on, not moved - as many of each kind as it
            // had as it last existed, together.
            effects::put_the_subjects_counters_on_target,
            "Whenever a permanent you control leaves the battlefield, if it had counters on it, put those counters on target permanent you control.",
        )
        .targets(&[targets::PERMANENT_YOU_CONTROL]),
        ability(
            cost("{4}{W}"),
            move_any_number_of_counters,
            "{4}{W}: Move any number of counters from target permanent you control onto a second target permanent you control.",
        )
        .targets(&[targets::PERMANENT_YOU_CONTROL, target(second_permanent_you_control)]),
    ],
    ..oracle::RESOURCEFUL_DEFENSE
};
