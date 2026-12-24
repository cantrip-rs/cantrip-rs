use cantrip_api::*;
use cantrip_mechanics::{convert, living_metal::LIVING_METAL, more_than_meets_the_eye, targets, triggers};
use cantrip_oracle as oracle;

/// "Up to one other target tapped creature or Vehicle" (CR 115.1, 301.7).
fn other_tapped_creature_or_vehicle(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if id != asker.source && targets::creature_or_vehicle(q, id) && q.obj(id).tapped)
}

/// "Exile [it]. For as long as that card remains exiled, its owner may play it" (CR 406.2, 601.3, 305.1, 607.2a): the owner of the
/// card, not who controlled the permanent, under the usual timing and costs. An exiled token is not a card (CR 111.7).
fn exile_and_its_owner_may_play(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let by = g.linked(item);
    for card in g.exile_with(&[permanent], by, false) {
        if g.obj(card).zone.is(ZoneKind::Exile) {
            let owner = g.obj(card).owner;
            g.allow_play(card, owner, PlayGrant { lands: true, ..PlayGrant::CAST });
        }
    }
    Ok(())
}

/// Whether `played`, a spell just cast or a land just played, was played out of exile as an object `by` had exiled (CR 607.2a). It is a
/// new object (CR 400.7), so the exiled one is found through the move that made it.
fn was_exiled_with(q: &dyn Query, played: ObjectId, by: Linked) -> bool {
    [ZoneReason::Cast, ZoneReason::PlayLand].into_iter().any(|reason| {
        q.history().select(EventQuery::kind(EventMask::ZONE_CHANGE).reason(reason).object(played)).rev().any(|r| match r.event {
            Event::ZoneChange { old, new, from, .. } if new == played => {
                from.is(ZoneKind::Exile) && q.obj(old).exiled.is_some_and(|exiled| exiled.is_by_in(q.state(), by))
            }
            _ => false,
        })
    })
}

/// "Whenever a player plays a card exiled with Prowl" (CR 701.18a, 607.2a): any player casts it or plays it as a land, whatever let
/// them; it is the object that was played, in exile, that Prowl exiled.
fn a_player_plays_a_card_exiled_with_this(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let played = match event {
        Event::SpellCast { spell, .. } => *spell,
        Event::LandPlayed { land, .. } => *land,
        _ => return None,
    };
    if was_exiled_with(q, played, q.linked_to(me)) { Fired::PLAIN } else { None }
}

/// "Whenever another creature or Vehicle you control enters" (CR 603.6a, 301.7).
fn another_creature_or_vehicle_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if *new != me.source && to.is(ZoneKind::Battlefield) && q.controller(*new) == me.controller && targets::is_creature_or_vehicle(&q.chars(*new)) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Put a +1/+1 counter on Prowl. If this is the second time this ability has resolved this turn, convert Prowl": the history holds the
/// resolutions before this one.
fn counter_then_convert_the_second_time(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::PlusOne, 1);
    if g.history().resolutions(item) == 1 { convert::convert_self(g, item) } else { Ok(()) }
}

pub static BACK: CardDef = CardDef {
    statics: &[LIVING_METAL],
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_creature_or_vehicle_you_control_enters),
        counter_then_convert_the_second_time,
        "Whenever another creature or Vehicle you control enters, put a +1/+1 counter on Prowl. If this is the second time this ability has resolved this turn, convert Prowl.",
    )],
    ..oracle::PROWL_PURSUIT_VEHICLE
};

pub static CARD: CardDef = CardDef {
    ways: &[more_than_meets_the_eye::way(mana("{2}{W}"), "More Than Meets the Eye {2}{W} (You may cast this card converted for {2}{W}.)")],
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            exile_and_its_owner_may_play,
            "Whenever Prowl attacks, exile up to one other target tapped creature or Vehicle. For as long as that card remains exiled, its owner may play it.",
        )
        .targets(&[target(other_tapped_creature_or_vehicle).optional()]),
        triggered(
            when_asked(EventMask(EventMask::SPELL_CAST.0 | EventMask::LAND_PLAYED.0), a_player_plays_a_card_exiled_with_this),
            convert::draw_a_card_and_convert_self,
            "Whenever a player plays a card exiled with Prowl, you draw a card and convert Prowl.",
        ),
    ],
    back: Some(&BACK),
    ..oracle::PROWL_STOIC_STRATEGIST
};
