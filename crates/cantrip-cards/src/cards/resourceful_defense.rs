use cantrip_api::*;
use cantrip_mechanics::{counters, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "A second target permanent you control" (CR 115.1): a permanent you control that the first target did not choose - the two
/// targets must be different permanents (Daghatar the Adamant's ruling for the same wording, 2014-11-24; CR 115.3 alone would
/// let one object be chosen for both instances of "target").
fn second_permanent_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::permanent_you_control_filter(q, asker, t) && !q.chosen_targets().contains(&t)
}

/// "Move any number of counters from target permanent you control onto a second target permanent you control" (CR 122.5,
/// 608.2d): `counters::move_any_number_onto` from the first alone. If either target is illegal by now, no counter is moved (CR 608.2b,
/// 122.5).
fn move_any_number_of_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(from), Some(onto)) = (targets::object(g, item, 0), targets::object(g, item, 1)) else { return Ok(()) };
    counters::move_any_number_onto(g, item, &[from], onto)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::permanent_you_control_with_counters_leaves),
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
