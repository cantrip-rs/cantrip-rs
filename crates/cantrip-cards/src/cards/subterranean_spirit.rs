use cantrip_api::*;
use cantrip_mechanics::{effects, protection};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[protection::from::<{ Color::Red as u8 }>("Protection from red")],
    abilities: &[ability(
        TAP,
        effects::damage_each_creature_without_flying::<1>,
        "{T}: This creature deals 1 damage to each creature without flying.",
    )],
    ..oracle::SUBTERRANEAN_SPIRIT
};
