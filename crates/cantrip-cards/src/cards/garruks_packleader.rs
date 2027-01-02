use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever another creature you control with power 3 or greater enters, you may draw a card" (CR 603.6a, 121.1): the entering
/// creature is any other one under your control, its power read as it enters (its 2012-07-01 rulings). Packleader itself entering
/// does not set it off.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::another_creature_you_control_with_power_between_enters::<3, { i32::MAX }>),
        effects::may_draw_a_card,
        "Whenever another creature you control with power 3 or greater enters, you may draw a card.",
    )],
    ..oracle::GARRUKS_PACKLEADER
};
