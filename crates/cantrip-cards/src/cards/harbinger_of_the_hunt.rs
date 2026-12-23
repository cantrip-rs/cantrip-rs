use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{2}{R}"),
            effects::damage_each_creature_without_flying::<1>,
            "{2}{R}: This creature deals 1 damage to each creature without flying.",
        ),
        ability(
            cost("{2}{G}"),
            |g, item| effects::damage_each_other_creature_with_flying(g, item, 1),
            "{2}{G}: This creature deals 1 damage to each other creature with flying.",
        ),
    ],
    ..oracle::HARBINGER_OF_THE_HUNT
};
