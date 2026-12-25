use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_YOU_CONTROL_ENTERS,
        effects::subject_explores,
        "Whenever a creature you control enters, it explores.",
    )],
    ..oracle::PATH_OF_DISCOVERY
};
