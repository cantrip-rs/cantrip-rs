use cantrip_api::*;
use cantrip_mechanics::{lands, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        lands::return_a_land,
        "When this creature enters, return a land you control to its owner's hand.",
    )],
    ..oracle::NOGGLE_BRIDGEBREAKER
};
