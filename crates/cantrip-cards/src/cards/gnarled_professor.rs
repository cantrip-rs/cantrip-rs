use cantrip_api::*;
use cantrip_mechanics::learn;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Trample",
    ],
    abilities: &[
        triggered(THIS_ENTERS, learn::learn, "When this creature enters, learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or discard a card to draw a card.)"),
    ],
    ..oracle::GNARLED_PROFESSOR
};
