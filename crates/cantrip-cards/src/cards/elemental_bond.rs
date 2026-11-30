use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control with power 3 or greater enters, draw a card." (CR 603.6a): the creature's power is read as
/// it enters, with the static abilities and the counters it entered with; a pump after it entered sets nothing off (the
/// 2025-10-02 ruling). The text has no intervening "if" (CR 603.4), so a power lowered once it has triggered still draws.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::creature_you_control_with_power_at_least_enters::<3>),
        |g, item| effects::draw(g, item, 1),
        "Whenever a creature you control with power 3 or greater enters, draw a card.",
    )],
    ..oracle::ELEMENTAL_BOND
};
