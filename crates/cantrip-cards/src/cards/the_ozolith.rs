use cantrip_api::*;
use cantrip_mechanics::effects::{self, ask_may};
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::BEGINNING_OF_YOUR_COMBAT;
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "MoveCounters",
    "move all counters from The Ozolith onto the target creature?",
    "Chosen as the ability resolves; all of them or none",
    "Move them",
    "Don't",
);

/// "Whenever a creature you control leaves the battlefield, if it had counters on it" (CR 603.6c, 603.10a, 603.4): looked back
/// on, so the creature is judged as it last was on the battlefield - a creature then, under the controller it last had, with
/// counters of any kind. Each creature is its own event, so creatures leaving together trigger once each, and The Ozolith
/// leaving with them still sees them. The trigger is about that creature, whose counters are put on The Ozolith.
fn creature_with_counters_leaves(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, .. }
            if from.is(ZoneKind::Battlefield)
                && q.chars(*old).is(CardType::Creature)
                && q.obj(*old).controller == me.controller
                && q.obj(*old).has_counters() =>
        {
            Fired::about(Target::Object(*old))
        }
        _ => None,
    }
}

/// "Put those counters on The Ozolith" (CR 122.8): not moved off the creature, but as many of each kind as it had as it last
/// existed put on The Ozolith together (the rulings). None if The Ozolith has left the battlefield by now (CR 400.7).
fn put_those_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    effects::put_counters_of_on(g, creature, item.object);
    Ok(())
}

/// "If The Ozolith has counters on it" (CR 603.4): checked as combat begins and again as the ability resolves.
fn has_counters(q: &dyn Query, asker: &Asker) -> bool {
    q.obj(asker.source).has_counters()
}

/// "You may move all counters from The Ozolith onto target creature" (CR 122.5): chosen as the ability resolves (the rulings),
/// all of them or none - never only some. Nothing moves if the target is illegal by now (CR 608.2b) or The Ozolith has left
/// the battlefield (the rulings).
fn move_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    if ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        g.move_all_counters(item.object, creature);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, creature_with_counters_leaves),
            put_those_counters,
            "Whenever a creature you control leaves the battlefield, if it had counters on it, put those counters on The Ozolith.",
        ),
        triggered(
            BEGINNING_OF_YOUR_COMBAT,
            move_counters,
            "At the beginning of combat on your turn, if The Ozolith has counters on it, you may move all counters from The Ozolith onto target creature.",
        )
        .condition(has_counters)
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::THE_OZOLITH
};
