use cantrip_api::*;
use cantrip_mechanics::{TAP_AN_UNTAPPED_CREATURE, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP_AN_UNTAPPED_CREATURE, effects::tap_targets, "Tap an untapped creature you control: Tap target artifact, creature, or land.")
        .targets(&[targets::ARTIFACT_CREATURE_OR_LAND])],
    ..oracle::OPPOSITION
};
