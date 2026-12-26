use cantrip_api::*;
use cantrip_mechanics::{morph, regenerate, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_TURNED_FACE_UP,
        regenerate::target_effect,
        "When this creature is turned face up, regenerate target creature.",
    )
    .targets(&[targets::CREATURE])],
    ways: &[morph::way(Cost::mana(mana("{W}")), "Morph {W}")],
    ..oracle::DARU_MENDER
};
