use cantrip_api::*;
use cantrip_mechanics::{effects, mana, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::gain_life_amount::<3>, "When this Aura enters, you gain 3 life.")],
    statics: &[mana::ENCHANTED_LAND_HAS_TAP_ADD_TWO_ANY_ONE_COLOR],
    delayed: &[mana::TAP_ADD_TWO_ANY_ONE_COLOR],
    enchant: Some(targets::LAND),
    ..oracle::GIFT_OF_PARADISE
};
