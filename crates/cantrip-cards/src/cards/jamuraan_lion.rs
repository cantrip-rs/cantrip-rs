use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{W}").and(TAP), effects::first_target_cant_block_this_turn, "{W}, {T}: Target creature can't block this turn.")
        .targets(&[targets::CREATURE])],
    ..oracle::JAMURAAN_LION
};
