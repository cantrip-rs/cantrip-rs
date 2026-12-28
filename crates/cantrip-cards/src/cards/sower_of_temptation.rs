use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::gain_control_of_target_while_source_on_battlefield,
        "When this creature enters, gain control of target creature for as long as this creature remains on the battlefield.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::SOWER_OF_TEMPTATION
};
