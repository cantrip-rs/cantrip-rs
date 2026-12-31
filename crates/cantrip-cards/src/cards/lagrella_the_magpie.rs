use cantrip_api::*;
use cantrip_mechanics::{select, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Any number of other target creatures controlled by different players" (CR 115.1d, 601.2c).
const ANY_OTHER_CREATURES_OF_DIFFERENT_PLAYERS: TargetSpec =
    TargetSpec { min: 0, max: TargetSpec::ANY_NUMBER, ..targets::OTHER_CREATURE }.together(select::CONTROLLED_BY_DIFFERENT_PLAYERS);

/// "Exile ... until Lagrella leaves the battlefield. When an exiled card enters under your control this way, put two +1/+1
/// counters on it." (CR 610.3, 603.7): the delayed triggered ability is set up as this resolves (the 2022-04-29 ruling), one
/// for each card exiled, so it goes on whatever Lagrella loses or becomes. With Lagrella gone already nothing is exiled (CR
/// 610.3b) and nothing is set up. A merged permanent is a card exiled for each of its components (CR 731.3c), each to enter as its
/// own permanent.
fn exile_until_lagrella_leaves(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    g.exile_with(&creatures, g.linked(item), true);
    let exiled: Vec<ObjectId> = creatures.iter().flat_map(|&creature| g.became_all(creature)).collect();
    let me = g.card_id(&CARD);
    for card in exiled {
        g.delayed_trigger(DelayedWhen::WhenEvent, item.object, item.controller, AbilityRef::delayed(me, 0), Target::Object(card));
    }
    Ok(())
}

/// The exiled card entering the battlefield by the return "until Lagrella leaves" makes (CR 610.3): its link still says it
/// is "until" a permanent that has left - one phased out has not (CR 702.26d) - and it enters under the control of the ability's
/// controller. Another effect that puts it onto the battlefield first (Oblivion Sower) is not "this way" (the 2022-04-29 ruling).
fn returns_under_your_control(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { old, new, from, to, .. } = *event else { return None };
    if old != me.source || !from.is(ZoneKind::Exile) || !to.is(ZoneKind::Battlefield) || q.controller(new) != me.controller {
        return None;
    }
    let link = q.obj(old).exiled?;
    let lagrella = q.obj(link.by);
    let left = lagrella.became.is_some() || !matches!(lagrella.zone.kind(), ZoneKind::Battlefield | ZoneKind::PhasedOut);
    Fired::PLAIN.filter(|_| link.until_leaves && left)
}

/// "Put two +1/+1 counters on it" (CR 122.1a): nothing if it has left the battlefield since (CR 400.7).
fn two_counters_on_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    // The ability is about the exiled card it was set up for; the creature is what that card became (CR 400.7e).
    let Some(creature) = item.subject.object().and_then(|card| g.found_after_move(card)) else { return Ok(()) };
    g.add_counters(creature, CounterKind::PlusOne, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        exile_until_lagrella_leaves,
        "When Lagrella enters, exile any number of other target creatures controlled by different players until Lagrella leaves the battlefield. When an exiled card enters under your control this way, put two +1/+1 counters on it.",
    )
    .targets(&[ANY_OTHER_CREATURES_OF_DIFFERENT_PLAYERS])],
    delayed: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, returns_under_your_control),
        two_counters_on_it,
        "When an exiled card enters under your control this way, put two +1/+1 counters on it.",
    )],
    ..oracle::LAGRELLA_THE_MAGPIE
};
