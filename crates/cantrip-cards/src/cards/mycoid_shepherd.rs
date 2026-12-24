use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature or another creature you control with power 5 or greater dies, you may gain 5 life." (CR 700.4, 603.10a,
/// 119.3, 608.2d): the creature's power as it last was on the battlefield; the source itself counts whatever its power.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_creature_you_control_with_power_at_least::<5>),
        effects::may_gain_life_amount::<5>,
        "Whenever this creature or another creature you control with power 5 or greater dies, you may gain 5 life.",
    )],
    ..oracle::MYCOID_SHEPHERD
};
