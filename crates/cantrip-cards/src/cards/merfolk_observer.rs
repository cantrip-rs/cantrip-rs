use cantrip_api::*;
use cantrip_mechanics::{library::look_at_target_players_top, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        look_at_target_players_top::<1>,
        "When this creature enters, look at the top card of target player's library.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::MERFOLK_OBSERVER
};
