use cantrip_api::*;
use cantrip_mechanics::{effects, mutate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[mutate::way(mana("{5}{U}"), "Mutate {5}{U}")],
    abilities: &[triggered(mutate::THIS_MUTATES, effects::gain_control_of_target, "Whenever this creature mutates, gain control of target noncreature artifact.")
        .targets(&[targets::NONCREATURE_ARTIFACT])],
    ..oracle::SOUVENIR_SNATCHER
};
