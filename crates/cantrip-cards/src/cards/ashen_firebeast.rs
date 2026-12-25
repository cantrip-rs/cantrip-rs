use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{R}"),
        effects::damage_each_creature_without_flying::<1>,
        "{1}{R}: This creature deals 1 damage to each creature without flying.",
    )],
    ..oracle::ASHEN_FIREBEAST
};
