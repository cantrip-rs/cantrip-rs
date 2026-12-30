use cantrip_api::*;
use cantrip_mechanics::{effects, TAP_AN_UNTAPPED_CREATURE};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP_AN_UNTAPPED_CREATURE,
        effects::this_gets::<1, 1>,
        "Tap an untapped creature you control: This creature gets +1/+1 until end of turn.",
    )],
    ..oracle::TOPAN_ASCETIC
};
