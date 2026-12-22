use cantrip_api::*;
use cantrip_mechanics::{regenerate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{G}{G}{G}{G}").and(TAP),
        regenerate::target_effect,
        "{G}{G}{G}{G}, {T}: Regenerate target creature.",
    ).targets(&[targets::CREATURE])],
    ..oracle::NIALL_SILVAIN
};
