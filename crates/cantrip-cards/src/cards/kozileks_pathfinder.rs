use cantrip_api::*;
use cantrip_mechanics::{combat, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{C}"),
        combat::target_creature_cant_block_this_creature_this_turn,
        "{C}: Target creature can't block this creature this turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::KOZILEKS_PATHFINDER
};
