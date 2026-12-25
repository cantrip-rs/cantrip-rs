use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::{THIS_DIES, THIS_ENTERS}};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            effects::shuffle_your_hand_into_library_then_draw_that_many,
            "When this creature enters, shuffle the cards from your hand into your library, then draw that many cards.",
        ),
        triggered(
            THIS_DIES,
            effects::shuffle_your_hand_into_library_then_draw_that_many,
            "When this creature dies, shuffle the cards from your hand into your library, then draw that many cards.",
        ),
    ],
    ..oracle::WHIRLPOOL_DRAKE
};
