use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, you draw a card and you lose 1 life." (CR 603.6a, 121.1, 119.3)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::draw_a_card_and_lose_1_life, "When this creature enters, you draw a card and you lose 1 life.")],
    ..oracle::DUSK_LEGION_ZEALOT
};
