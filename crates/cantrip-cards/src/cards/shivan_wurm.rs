use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::return_a_creature_of_either_color_you_control::<{ Color::Red as u8 }, { Color::Green as u8 }>,
        "When this creature enters, return a red or green creature you control to its owner's hand.",
    )],
    ..oracle::SHIVAN_WURM
};
