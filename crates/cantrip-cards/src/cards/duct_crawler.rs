use cantrip_api::*;
use cantrip_mechanics::{combat, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{R}"),
        combat::target_creature_cant_block_this_creature_this_turn,
        "{1}{R}: Target creature can't block this creature this turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::DUCT_CRAWLER
};
