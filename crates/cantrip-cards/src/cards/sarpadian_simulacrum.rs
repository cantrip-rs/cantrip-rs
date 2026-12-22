use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Haste",
    ],
    abilities: &[
        ability(
            cost("{3}{R}").and(SACRIFICE_THIS),
            effects::damage_first_target::<4>,
            "{3}{R}, Sacrifice this creature: It deals 4 damage to target creature.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::SARPADIAN_SIMULACRUM
};
