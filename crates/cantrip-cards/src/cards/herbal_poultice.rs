use cantrip_api::*;
use cantrip_mechanics::{regenerate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}").and(SACRIFICE_THIS), regenerate::target_effect, "{3}, Sacrifice this artifact: Regenerate target creature.")
        .targets(&[targets::CREATURE])],
    ..oracle::HERBAL_POULTICE
};
