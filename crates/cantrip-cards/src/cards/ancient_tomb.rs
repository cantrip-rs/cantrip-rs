use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add_n(Mana::C, 2).by(mana::add_and_hurt::<{ Mana::C as u8 }, 2, 2>), "{T}: Add {C}{C}. Ancient Tomb deals 2 damage to you.")],
    ..oracle::ANCIENT_TOMB
};
