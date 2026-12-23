use cantrip_api::*;
use cantrip_mechanics::{effects, targets::filters};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        sacrifice(1, filters::artifact),
        effects::damage_each_creature_without_flying::<1>,
        "Sacrifice an artifact: This creature deals 1 damage to each creature without flying.",
    )],
    ..oracle::KRARK_CLAN_SHAMAN
};
