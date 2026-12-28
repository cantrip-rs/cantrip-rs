use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::another_permanent_you_control_with_counters_leaves),
        |g, item| tokens::investigate(g, item.controller),
        "Whenever another permanent you control leaves the battlefield, if it had counters on it, investigate.",
    )],
    ..oracle::ANGELIC_SLEUTH
};
