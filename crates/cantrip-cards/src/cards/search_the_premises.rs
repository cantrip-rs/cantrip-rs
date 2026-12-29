use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::creature_attacks_you_or_a_planeswalker_you_control),
        |g, item| tokens::investigate(g, item.controller),
        "Whenever a creature attacks you or a planeswalker you control, investigate.",
    )],
    ..oracle::SEARCH_THE_PREMISES
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
