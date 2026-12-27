use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        |g, item| effects::target_player_gains_life(g, item, 4),
        "When this creature enters, target player gains 4 life.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::SKYSTREAMER
};
