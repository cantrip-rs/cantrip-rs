use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, you draw two cards and you lose 2 life." (CR 603.6a, 121.1, 119.3)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::draw_two_cards_and_lose_2_life, "When this creature enters, you draw two cards and you lose 2 life.")],
    ..oracle::PHYREXIAN_GARGANTUA
};
