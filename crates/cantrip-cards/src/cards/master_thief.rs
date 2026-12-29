use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::gain_control_of_target_while_you_control_source,
        "When this creature enters, gain control of target artifact for as long as you control this creature.",
    )
    .targets(&[targets::ARTIFACT])],
    ..oracle::MASTER_THIEF
};
