use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::destroy_all_of_two_types::<{ CardType::Artifact as u8 }, { CardType::Enchantment as u8 }>),
    ..oracle::PURIFY
};
