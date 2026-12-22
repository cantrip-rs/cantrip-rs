use cantrip_api::*;
use cantrip_mechanics::{regenerate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(SACRIFICE_THIS, regenerate::target_effect, "Sacrifice this artifact: Regenerate target artifact.")
        .targets(&[targets::ARTIFACT])],
    ..oracle::WELDING_JAR
};
