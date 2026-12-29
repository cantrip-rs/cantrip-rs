use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ARTIFACT_YOU_CONTROL_ENTERS,
        |g, item| effects::may_discard_to_draw(g, item, 1),
        "Whenever an artifact you control enters, you may discard a card. If you do, draw a card.",
    )],
    ..oracle::QUICKSMITH_GENIUS
};
