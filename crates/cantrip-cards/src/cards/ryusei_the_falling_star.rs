use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        effects::damage_each_creature_without_flying::<5>,
        "When Ryusei dies, it deals 5 damage to each creature without flying.",
    )],
    ..oracle::RYUSEI_THE_FALLING_STAR
};
