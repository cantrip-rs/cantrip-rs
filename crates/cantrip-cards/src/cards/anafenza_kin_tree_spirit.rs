use cantrip_api::*;
use cantrip_mechanics::bolster;
use cantrip_mechanics::triggers::{another_nontoken_you_control_enters, CREATURE_TYPE};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_nontoken_you_control_enters::<CREATURE_TYPE>),
        bolster::effect::<1>,
        "Whenever another nontoken creature you control enters, bolster 1.",
    )],
    ..oracle::ANAFENZA_KIN_TREE_SPIRIT
};
