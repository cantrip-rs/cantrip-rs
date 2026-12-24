use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::ARTIFACT_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        ARTIFACT_ENTERS,
        effects::this_gets::<4, 4>,
        "Whenever an artifact enters, this creature gets +4/+4 until end of turn.",
    )],
    ..oracle::VERMICULOS
};
