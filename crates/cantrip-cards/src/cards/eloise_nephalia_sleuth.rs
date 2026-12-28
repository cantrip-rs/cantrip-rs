use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::ANOTHER_CREATURE_YOU_CONTROL_DIES,
            |g, item| tokens::investigate(g, item.controller),
            "Whenever another creature you control dies, investigate.",
        ),
        triggered(
            triggers::YOU_SACRIFICE_A_TOKEN,
            |g, item| effects::surveil(g, item, 1),
            "Whenever you sacrifice a token, surveil 1.",
        ),
    ],
    ..oracle::ELOISE_NEPHALIA_SLEUTH
};
