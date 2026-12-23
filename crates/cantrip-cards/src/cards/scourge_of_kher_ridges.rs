use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}{R}"),
            effects::damage_each_creature_without_flying::<2>,
            "{1}{R}: This creature deals 2 damage to each creature without flying.",
        ),
        ability(
            cost("{5}{R}"),
            |g, item| effects::damage_each_other_creature_with_flying(g, item, 6),
            "{5}{R}: This creature deals 6 damage to each other creature with flying.",
        ),
    ],
    ..oracle::SCOURGE_OF_KHER_RIDGES
};
