use cantrip_api::*;
use cantrip_mechanics::{effects, mana, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::LAND),
    abilities: &[triggered(THIS_ENTERS, |g, item| effects::draw(g, item, 1), "When this Aura enters, draw a card.")],
    statics: &[mana::ENCHANTED_LAND_HAS_TAP_ADD_ANY_COLOR_ONE],
    delayed: &[mana::TAP_ADD_ANY_COLOR_ONE],
    ..oracle::ABUNDANT_GROWTH
};
