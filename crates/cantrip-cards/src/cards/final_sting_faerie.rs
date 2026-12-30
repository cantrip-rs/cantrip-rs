use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::destroy_first_target,
        "When this creature enters, destroy target creature that was dealt damage this turn.",
    )
    .targets(&[targets::CREATURE_THAT_WAS_DEALT_DAMAGE_THIS_TURN])],
    ..oracle::FINAL_STING_FAERIE
};
