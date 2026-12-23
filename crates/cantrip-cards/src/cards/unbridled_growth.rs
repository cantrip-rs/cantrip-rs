use cantrip_api::*;
use cantrip_mechanics::{effects, mana, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::LAND),
    statics: &[mana::ENCHANTED_LAND_HAS_TAP_ADD_ANY_COLOR_ONE],
    delayed: &[mana::TAP_ADD_ANY_COLOR_ONE],
    abilities: &[ability(SACRIFICE_THIS, |g, item| effects::draw(g, item, 1), "Sacrifice this Aura: Draw a card.")],
    ..oracle::UNBRIDLED_GROWTH
};
