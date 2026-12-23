use cantrip_api::*;
use cantrip_mechanics::{populate, triggers};
use cantrip_oracle as oracle;

/// "Whenever a nontoken creature you control with power 4 or greater enters" (CR 603.6a): `triggers::nontoken_you_control_enters` for a
/// creature whose power is 4 or greater as it is on the battlefield, with the counters it entered with and what continuous effects
/// make of it.
fn nontoken_creature_with_power_4_or_greater_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, .. } if q.chars(*new).power.is_some_and(|power| power >= 4) => {
            triggers::nontoken_you_control_enters::<{ triggers::CREATURE_TYPE }>(q, me, event)
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, nontoken_creature_with_power_4_or_greater_enters),
        populate::populate,
        "Whenever a nontoken creature you control with power 4 or greater enters, populate. (Create a token that's a copy of a creature token you control.)",
    )],
    ..oracle::LIFE_FINDS_A_WAY
};
