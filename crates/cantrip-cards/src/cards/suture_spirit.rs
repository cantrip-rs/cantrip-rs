use cantrip_api::*;
use cantrip_mechanics::{regenerate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{W/B}{W/B}{W/B}"),
        regenerate::target_effect,
        "{W/B}{W/B}{W/B}: Regenerate target creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::SUTURE_SPIRIT
};
