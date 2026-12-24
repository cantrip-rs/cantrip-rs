use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::HISTORIC_SPELL_YOU_CAST,
        |g, item| tokens::investigate(g, item.controller),
        "Whenever you cast a historic spell, investigate. This ability triggers only once each turn.",
    )
    .triggers_each_turn(1)],
    ..oracle::SARAH_JANE_SMITH
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
