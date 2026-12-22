use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        effects::may_discard_hand_then_draw_that_many,
        "At the beginning of your upkeep, you may discard all the cards in your hand. If you do, draw that many cards.",
    )],
    ..oracle::FORGOTTEN_CREATION
};
