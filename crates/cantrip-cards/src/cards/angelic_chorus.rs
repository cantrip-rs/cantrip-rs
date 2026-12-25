use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_YOU_CONTROL_ENTERS,
        effects::gain_life_equal_to_subject_toughness,
        "Whenever a creature you control enters, you gain life equal to its toughness.",
    )],
    ..oracle::ANGELIC_CHORUS
};
