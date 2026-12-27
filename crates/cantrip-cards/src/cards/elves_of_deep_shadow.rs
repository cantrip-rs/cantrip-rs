use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP,
        add(Mana::B).by(mana::add_and_hurt::<{ Mana::B as u8 }, 1, 1>),
        "{T}: Add {B}. This creature deals 1 damage to you.",
    )],
    ..oracle::ELVES_OF_DEEP_SHADOW
};
