use cantrip_api::*;
use cantrip_mechanics::{effects, mutate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[mutate::way(mana("{1}{G}{G}"), "Mutate {1}{G}{G}")],
    abilities: &[triggered(mutate::THIS_MUTATES, effects::destroy_first_target, "Whenever this creature mutates, destroy target artifact or enchantment an opponent controls.")
        .targets(&[targets::ARTIFACT_OR_ENCHANTMENT_AN_OPPONENT_CONTROLS])],
    ..oracle::GEMRAZER
};
