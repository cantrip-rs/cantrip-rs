use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        effects::first_target_cant_attack_or_block_this_turn,
        "{T}: Target creature can't attack or block this turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::THUNDERSONG_TRUMPETER
};
