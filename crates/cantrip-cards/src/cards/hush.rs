use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// Destroy all enchantments. (CR 701.8a)
pub static CARD: CardDef = CardDef {
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    spell: spell(&[], effects::destroy_all_of_type::<{ CardType::Enchantment as u8 }>),
    ..oracle::HUSH
};
