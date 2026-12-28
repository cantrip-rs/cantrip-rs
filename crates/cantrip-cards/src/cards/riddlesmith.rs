use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ARTIFACT_SPELL_YOU_CAST,
        effects::may_draw_then_discard,
        "Whenever you cast an artifact spell, you may draw a card. If you do, discard a card.",
    )],
    ..oracle::RIDDLESMITH
};
