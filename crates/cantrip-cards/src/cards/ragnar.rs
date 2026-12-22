use cantrip_api::*;
use cantrip_mechanics::{regenerate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{G}{W}{U}, {T}"), regenerate::target_effect, "{G}{W}{U}, {T}: Regenerate target creature.")
        .targets(&[targets::CREATURE])],
    ..oracle::RAGNAR
};
