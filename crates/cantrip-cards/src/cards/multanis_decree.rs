use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::destroy_all_of_type_and_gain_life_for_each::<{ CardType::Enchantment as u8 }, 2>),
    ..oracle::MULTANIS_DECREE
};
