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
            cost("{G}"),
            effects::this_gets::<1, 1>,
            "{G}: This creature gets +1/+1 until end of turn.",
        ),
        ability(
        cost("{3}{G}").and(SACRIFICE_THIS),
        effects::damage_first_target::<2>,
        "{3}{G}, Sacrifice this creature: It deals 2 damage to any target.",
    )
    .targets(&[targets::ANY]),
    ],
    ..oracle::UNYARO_BEES
};
