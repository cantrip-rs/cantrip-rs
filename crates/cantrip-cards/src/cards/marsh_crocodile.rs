use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // Not optional, so this creature returns itself when it is the only one (CR 608.2d).
        triggered(
            THIS_ENTERS,
            effects::return_a_creature_of_either_color_you_control::<{ Color::Blue as u8 }, { Color::Black as u8 }>,
            "When this creature enters, return a blue or black creature you control to its owner's hand.",
        ),
        triggered(THIS_ENTERS, effects::each_player_discards_a_card, "When this creature enters, each player discards a card."),
    ],
    ..oracle::MARSH_CROCODILE
};
