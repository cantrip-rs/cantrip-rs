use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            effects::return_a_creature_of_either_color_you_control::<{ Color::Blue as u8 }, { Color::Black as u8 }>,
            "When this creature enters, return a blue or black creature you control to its owner's hand.",
        ),
        ability(life(1), effects::return_this_to_hand, "Pay 1 life: Return this creature to its owner's hand."),
    ],
    ..oracle::CAVERN_HARPY
};
