use cantrip_api::*;
use cantrip_mechanics::{regenerate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{W}, {T}"), regenerate::target_effect, "{W}, {T}: Regenerate target artifact.")
        .targets(&[targets::ARTIFACT])],
    ..oracle::LOXODON_MENDER
};
