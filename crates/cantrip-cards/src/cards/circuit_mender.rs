use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::{THIS_ENTERS, THIS_LEAVES}};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, |g, item| effects::gain_life(g, item, 2), "When this creature enters, you gain 2 life."),
        triggered(THIS_LEAVES, |g, item| effects::draw(g, item, 1), "When this creature leaves the battlefield, draw a card."),
    ],
    ..oracle::CIRCUIT_MENDER
};
