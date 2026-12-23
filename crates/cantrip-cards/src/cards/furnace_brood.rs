use cantrip_api::*;
use cantrip_mechanics::{regenerate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{R}"), regenerate::target_creature_cant_be_regenerated, "{R}: Target creature can't be regenerated this turn.")
        .targets(&[targets::CREATURE])],
    ..oracle::FURNACE_BROOD
};
