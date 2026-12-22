use cantrip_api::*;
use cantrip_mechanics::{effects, exert, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[exert::as_it_attacks(
        effects::first_target_cant_block_this_turn,
        "You may exert this creature as it attacks. When you do, target creature can't block this turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::AHN_CROP_CRASHER
};
