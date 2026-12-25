use cantrip_api::*;
use cantrip_mechanics::{effects, metalcraft, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::target_player_loses_n_life_you_gain_n::<4>,
        "Metalcraft — When this creature enters, if you control three or more artifacts, target player loses 4 life and you gain 4 life.",
    )
    .targets(&[targets::PLAYER])
    .condition(metalcraft)],
    ..oracle::BLEAK_COVEN_VAMPIRES
};
