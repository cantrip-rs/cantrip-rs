use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever your commander enters" (CR 603.6a, 903.3): a commander the ability's controller owns, whoever it enters under, this
/// creature too if it is the one.
fn your_commander_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield) && q.obj(*new).commander && q.obj(*new).owner == me.controller =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, your_commander_enters),
            effects::become_monarch,
            "Whenever your commander enters, you become the monarch.",
        ),
        ability(
            cost("{2}, {T}"),
            effects::two_plus_one_counters_on_target,
            "{2}, {T}: Put two +1/+1 counters on target creature or Vehicle. Activate only as a sorcery.",
        )
        .targets(&[targets::CREATURE_OR_VEHICLE])
        .sorcery_speed(),
    ],
    ..oracle::NAKIA_WAKANDAN_OPERATIVE
};
