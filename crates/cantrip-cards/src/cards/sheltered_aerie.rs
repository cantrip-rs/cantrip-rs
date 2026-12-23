use cantrip_api::*;
use cantrip_mechanics::{mana, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::LAND),
    statics: &[mana::ENCHANTED_LAND_HAS_TAP_ADD_TWO_ANY_ONE_COLOR],
    delayed: &[mana::TAP_ADD_TWO_ANY_ONE_COLOR],
    ..oracle::SHELTERED_AERIE
};
