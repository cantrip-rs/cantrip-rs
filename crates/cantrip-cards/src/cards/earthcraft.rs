use cantrip_api::*;
use cantrip_mechanics::{effects, TAP_AN_UNTAPPED_CREATURE, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP_AN_UNTAPPED_CREATURE, effects::untap_targets, "Tap an untapped creature you control: Untap target basic land.")
        .targets(&[targets::BASIC_LAND])],
    ..oracle::EARTHCRAFT
};
