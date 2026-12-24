use cantrip_api::*;
use cantrip_mechanics::{targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Another target nontoken artifact or creature you control" (CR 115.1, 109.5, 111.1): a nontoken artifact or creature on the
/// battlefield that is not the source and is controlled by its controller.
fn another_nontoken_artifact_or_creature_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    t != Target::Object(asker.source)
        && targets::nontoken_artifact_or_creature_filter(q, asker, t)
        && matches!(t, Target::Object(id) if q.controller(id) == asker.controller)
}

const ANOTHER_NONTOKEN_ARTIFACT_OR_CREATURE_YOU_CONTROL: TargetSpec = target(another_nontoken_artifact_or_creature_you_control);

/// "At the beginning of your upkeep, put an oil counter on another target nontoken artifact or creature you control" (CR 122.1):
/// nothing if the target is no longer legal (CR 608.2b).
fn put_an_oil_counter_on_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(target, CounterKind::Oil, 1);
    Ok(())
}

/// "{2}, {T}: Create a 1/1 red Phyrexian Goblin creature token" (CR 111.1).
fn create_a_goblin(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::PHYREXIAN_GOBLIN, 1)?;
    Ok(())
}

/// Whether an oil counter was removed this turn from `permanent` while `player` controlled it (CR 608.2h): walking back from its
/// controller now, or as it last was on the battlefield, each change of control hands it back to the player it came from.
fn oil_removed_while_controlled_by(q: &dyn Query, permanent: ObjectId, player: PlayerId) -> bool {
    let mut controller = q.obj(permanent).controller;
    let about = EventQuery::kind(EventMask(EventMask::COUNTERS.0 | EventMask::CONTROL_CHANGED.0)).object(permanent).this_turn();
    for record in q.history().select(about).rev() {
        match record.event {
            Event::ControlChanged { from, .. } => controller = from,
            Event::CountersRemoved { kind: CounterKind::Oil, .. } if controller == player => return true,
            _ => {}
        }
    }
    false
}

/// "Activate only if an oil counter was removed from a permanent you controlled this turn or a permanent with an oil counter on it
/// was put into a graveyard this turn" (CR 602.5b). A permanent that left is asked for the counters it had as it left (CR 603.10a),
/// whoever controlled it.
fn oil_removed_from_your_permanent_or_oiled_permanent_died(q: &dyn Query, asker: &Asker) -> bool {
    let history = q.history();
    history
        .select(EventQuery::kind(EventMask::COUNTERS).this_turn())
        .any(|r| matches!(r.event, Event::CountersRemoved { object, kind: CounterKind::Oil, .. } if oil_removed_while_controlled_by(q, object, asker.controller)))
        || history
            .select(EventQuery::kind(EventMask::ZONE_CHANGE).this_turn().from(ZoneKind::Battlefield).to(ZoneKind::Graveyard))
            .any(|r| matches!(r.event, Event::ZoneChange { old, .. } if q.obj(old).counters(CounterKind::Oil) > 0))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            put_an_oil_counter_on_target,
            "At the beginning of your upkeep, put an oil counter on another target nontoken artifact or creature you control.",
        )
        .targets(&[ANOTHER_NONTOKEN_ARTIFACT_OR_CREATURE_YOU_CONTROL]),
        ability(
            cost("{2}, {T}"),
            create_a_goblin,
            "{2}, {T}: Create a 1/1 red Phyrexian Goblin creature token. Activate only if an oil counter was removed from a permanent you controlled this turn or a permanent with an oil counter on it was put into a graveyard this turn.",
        )
        .condition(oil_removed_from_your_permanent_or_oiled_permanent_died),
    ],
    ..oracle::CHURNING_RESERVOIR
};

pub static EXTRA: &[&CardDef] = &[&tokens::PHYREXIAN_GOBLIN];
