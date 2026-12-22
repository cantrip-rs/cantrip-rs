use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{2}{R}").and(SACRIFICE_THIS),
            effects::damage_first_target::<2>,
            "{2}{R}, Sacrifice this creature: It deals 2 damage to target creature.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::BARBARIAN_LUNATIC
};
