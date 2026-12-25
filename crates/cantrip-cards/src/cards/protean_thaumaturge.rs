use cantrip_api::*;
use cantrip_mechanics::{copy, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ENCHANTMENT_YOU_CONTROL_ENTERS,
        copy::may_become_a_copy_that_keeps_this_ability,
        "Constellation — Whenever an enchantment you control enters, you may have this creature become a copy of another target creature, except it has this ability.",
    )
    .targets(&[targets::OTHER_CREATURE])],
    ..oracle::PROTEAN_THAUMATURGE
};
