use cantrip_api::*;
use cantrip_mechanics::amass::amass_orcs;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::ORC_ARMY];

/// "Whenever this creature or another creature you control with power 4 or greater dies, amass Orcs 2." (CR 700.4, 603.10a)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_creature_you_control_with_power_at_least::<4>),
        amass_orcs::<2>,
        "Whenever this creature or another creature you control with power 4 or greater dies, amass Orcs 2.",
    )],
    ..oracle::WARBEAST_OF_GORGOROTH
};
