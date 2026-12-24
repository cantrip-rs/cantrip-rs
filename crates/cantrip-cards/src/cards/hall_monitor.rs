use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{R}").and(TAP),
        effects::first_target_cant_block_this_turn,
        "{1}{R}, {T}: Target creature can't block this turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::HALL_MONITOR
};
