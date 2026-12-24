use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::ARTIFACT_YOU_CONTROL_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        ARTIFACT_YOU_CONTROL_ENTERS,
        effects::this_gets_and_gains_trample::<2, 0>,
        "Whenever an artifact you control enters, this creature gets +2/+0 and gains trample until end of turn.",
    )],
    ..oracle::SALIVATING_GREMLINS
};
