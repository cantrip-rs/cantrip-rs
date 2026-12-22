use cantrip_api::*;
use cantrip_mechanics::{card_types, mana};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add_by(mana::add_for_each_of_type::<{ Mana::G as u8 }, { card_types(&[CardType::Creature]) }>), "{T}: Add {G} for each creature you control.")],
    ..oracle::CIRCLE_OF_DREAMS_DRUID
};
