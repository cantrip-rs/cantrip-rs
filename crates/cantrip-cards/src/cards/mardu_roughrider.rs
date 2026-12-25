use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        effects::first_target_cant_block_this_turn,
        "Whenever this creature attacks, target creature can't block this turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::MARDU_ROUGHRIDER
};
