use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// Flying is the core's, read from the card's JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL_FROM_OUTSIDE_YOUR_HAND,
        |g, item| effects::draw(g, item, 1),
        "Whenever you cast a spell from anywhere other than your hand, draw a card.",
    )],
    ..oracle::VEGA_THE_WATCHER
};
