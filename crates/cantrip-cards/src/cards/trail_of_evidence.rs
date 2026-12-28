use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::INSTANT_OR_SORCERY_YOU_CAST};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        INSTANT_OR_SORCERY_YOU_CAST,
        |g, item| tokens::investigate(g, item.controller),
        "Whenever you cast an instant or sorcery spell, investigate.",
    )],
    ..oracle::TRAIL_OF_EVIDENCE
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
