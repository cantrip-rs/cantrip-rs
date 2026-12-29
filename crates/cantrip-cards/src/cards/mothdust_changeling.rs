use cantrip_api::*;
use cantrip_mechanics::{effects, TAP_AN_UNTAPPED_CREATURE};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP_AN_UNTAPPED_CREATURE,
        effects::this_gains_flying,
        "Tap an untapped creature you control: This creature gains flying until end of turn.",
    )],
    ..oracle::MOTHDUST_CHANGELING
};
