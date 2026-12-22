use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Constellation — Whenever an enchantment you control enters, target player mills two cards." (CR 603.6a, 207.2c, 701.17a)
    abilities: &[triggered(
        triggers::ENCHANTMENT_YOU_CONTROL_ENTERS,
        effects::target_player_mills::<2>,
        "Constellation — Whenever an enchantment you control enters, target player mills two cards.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::SAGE_OF_MYSTERIES
};
