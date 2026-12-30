use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Trample" is from the printed keywords. "Whenever a creature you control with power 4 or greater enters, put a +1/+1 counter on
/// this creature." (CR 603.6a): the power is read as the creature enters, with its static abilities and the counters it entered
/// with, and a pump after it entered does not count (`creature_you_control_with_power_at_least_enters`). Kiora, Behemoth Beckoner
/// and Garruk, Curse Breaker print the same threshold of 4.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::creature_you_control_with_power_at_least_enters::<4>),
        effects::plus_one_counter_on_this,
        "Whenever a creature you control with power 4 or greater enters, put a +1/+1 counter on this creature.",
    )],
    ..oracle::KRONCH_WRANGLER
};
