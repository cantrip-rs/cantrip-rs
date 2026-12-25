use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_YOU_CONTROL_WITH_FLYING_ENTERS,
        effects::this_gets::<1, 1>,
        "Whenever a creature you control with flying enters, this creature gets +1/+1 until end of turn.",
    )],
    ..oracle::WATERKIN_SHAMAN
};
