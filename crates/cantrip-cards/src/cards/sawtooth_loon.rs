use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            effects::return_a_creature_of_either_color_you_control::<{ Color::White as u8 }, { Color::Blue as u8 }>,
            "When this creature enters, return a white or blue creature you control to its owner's hand.",
        ),
        triggered(
            THIS_ENTERS,
            effects::draw_two_then_put_on_the_bottom::<2>,
            "When this creature enters, draw two cards, then put two cards from your hand on the bottom of your library.",
        ),
    ],
    ..oracle::SAWTOOTH_LOON
};
