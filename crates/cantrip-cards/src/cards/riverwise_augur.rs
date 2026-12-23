use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        |g, item| effects::draw_then_put_two_back(g, item, 3),
        "When this creature enters, draw three cards, then put two cards from your hand on top of your library in any order.",
    )],
    ..oracle::RIVERWISE_AUGUR
};
