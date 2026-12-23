use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{R}").and(SACRIFICE_THIS),
        effects::damage_each_creature_without_flying::<1>,
        "{R}, Sacrifice this creature: It deals 1 damage to each creature without flying.",
    )],
    ..oracle::BLOODFIRE_DWARF
};
