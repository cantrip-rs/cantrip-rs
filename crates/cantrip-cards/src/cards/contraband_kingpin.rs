use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever an artifact you control enters, scry 1" (CR 603.6a, 701.22a): this one included if it is an artifact.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ARTIFACT_YOU_CONTROL_ENTERS,
        effects::scry_one,
        "Whenever an artifact you control enters, scry 1.",
    )],
    ..oracle::CONTRABAND_KINGPIN
};
