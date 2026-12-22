use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ENCHANTMENT], effects::destroy_first_target),
    madness: Some(mana("{W}")),
    ..oracle::FRANTIC_PURIFICATION
};
