use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::CASCADE,
        ability(cost("{1}{U}{R}"), effects::return_this_to_hand, "{1}{U}{R}: Return this creature to its owner's hand."),
    ],
    ..oracle::ETHERIUM_HORN_SORCERER
};
