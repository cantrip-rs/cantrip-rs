use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target creature that hasn't been phased out with this Attraction": one that no ability of this Attraction has phased out
/// earlier in the game, by whichever player it was controlled. What phased out only because it was attached to such a creature
/// (CR 702.26g) was not chosen and may be. A creature that has left the battlefield since is a new object (CR 400.7).
fn not_phased_out_with_this(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Object(creature) = t else { return false };
    q.is_on_battlefield(creature)
        && q.chars(creature).is(CardType::Creature)
        && !q.history().select(EventQuery::kind(EventMask::PHASED_OUT)).any(|r| {
            matches!(r.event, Event::PhasedOut { permanent, indirect: false, .. } if permanent == creature)
                && matches!(r.cause, Cause::Ability { source, .. } if source == asker.source)
        })
}

/// "That creature phases out until you roll a 3 or less while rolling to visit your Attractions." (CR 610.4, 702.26)
fn phases_out_until_a_low_visit_roll(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.phase_out_until_visit_roll(creature, item);
    Ok(())
}

/// The visit ability's event (`attractions::THIS_IS_VISITED`), carrying the history's head as it triggers: a low roll after that,
/// before the ability resolves, keeps the creature in (CR 610.4c, `Game::phase_out_until_visit_roll`).
fn this_is_visited(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    matches!(event, Event::AttractionVisited { permanent, .. } if *permanent == source)
        .then(|| Fired { data: [q.history().head(), 0], ..Fired::default() })
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ATTRACTION_VISITED, this_is_visited),
        phases_out_until_a_low_visit_roll,
        "Visit — Choose target creature that hasn't been phased out with this Attraction. That creature phases out until you roll a 3 or less while rolling to visit your Attractions.",
    )
    .targets(&[target(not_phased_out_with_this)])],
    ..oracle::FERRIS_WHEEL
};
