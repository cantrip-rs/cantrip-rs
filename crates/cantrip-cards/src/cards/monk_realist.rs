use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::destroy_first_target, "When this creature enters, destroy target enchantment.")
        .targets(&[targets::ENCHANTMENT])],
    ..oracle::MONK_REALIST
};
