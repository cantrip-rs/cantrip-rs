use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::draw_a_card_then_scry::<2>, "When this creature enters, draw a card, then scry 2.")],
    ..oracle::SERUM_VISIONARY
};
