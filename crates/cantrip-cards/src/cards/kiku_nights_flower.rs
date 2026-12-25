use cantrip_api::*;
use cantrip_mechanics::{fight, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{B}{B}").and(TAP), fight::targets_damage_itself, "{2}{B}{B}, {T}: Target creature deals damage to itself equal to its power.")
        .targets(&[targets::CREATURE])],
    ..oracle::KIKU_NIGHTS_FLOWER
};
