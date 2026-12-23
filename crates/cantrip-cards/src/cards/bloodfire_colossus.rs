use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{R}").and(SACRIFICE_THIS),
        effects::damage_each_creature_and_player::<6>,
        "{R}, Sacrifice this creature: It deals 6 damage to each creature and each player.",
    )],
    ..oracle::BLOODFIRE_COLOSSUS
};
