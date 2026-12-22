use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_LEAVES,
        |g, item| effects::draw(g, item, 1),
        "When this creature leaves the battlefield, draw a card.",
    )],
    ..oracle::THALAKOS_SEER
};
