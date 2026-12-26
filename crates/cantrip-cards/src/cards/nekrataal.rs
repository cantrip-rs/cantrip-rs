use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &["First strike"],
    abilities: &[
        triggered(THIS_ENTERS, effects::destroy_first_target_no_regen, "When this creature enters, destroy target nonartifact, nonblack creature. That creature can't be regenerated.")
            .targets(&[targets::NONARTIFACT_NONBLACK_CREATURE]),
    ],
    ..oracle::NEKRATAAL
};
