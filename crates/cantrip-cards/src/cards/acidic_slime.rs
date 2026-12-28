use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::destroy_first_target, "When this creature enters, destroy target artifact, enchantment, or land.")
        .targets(&[targets::ARTIFACT_ENCHANTMENT_OR_LAND])],
    ..oracle::ACIDIC_SLIME
};
