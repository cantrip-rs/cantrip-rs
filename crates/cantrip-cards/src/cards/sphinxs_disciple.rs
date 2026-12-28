use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Inspired — Whenever this creature becomes untapped, draw a card" (CR 603.2, 121.1). Flying comes from the oracle.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BECOMES_UNTAPPED,
        |g, item| effects::draw(g, item, 1),
        "Inspired — Whenever this creature becomes untapped, draw a card.",
    )],
    ..oracle::SPHINXS_DISCIPLE
};
