use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{W/P}").and(TAP), effects::tap_targets, "{W/P}, {T}: Tap target creature.")
        .targets(&[targets::CREATURE])],
    ..oracle::BLINDING_SOULEATER
};
