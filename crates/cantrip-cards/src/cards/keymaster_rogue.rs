use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::return_a_creature_you_control_to_hand,
        "When this creature enters, return a creature you control to its owner's hand.",
    )],
    ..oracle::KEYMASTER_ROGUE
};
