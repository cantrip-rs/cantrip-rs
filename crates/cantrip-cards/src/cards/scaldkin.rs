use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        ability(
        cost("{2}{R}").and(SACRIFICE_THIS),
        effects::damage_first_target::<2>,
        "{2}{R}, Sacrifice this creature: It deals 2 damage to any target.",
    )
    .targets(&[targets::ANY]),
    ],
    ..oracle::SCALDKIN
};
