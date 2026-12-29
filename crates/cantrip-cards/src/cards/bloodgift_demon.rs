use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, target player draws a card and loses 1 life." (CR 503.1, 603.2, 115.1): the player is the
/// trigger's only target, and if it is no longer a legal target the ability does nothing (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        effects::target_player_draws_and_loses_life::<1, 1>,
        "At the beginning of your upkeep, target player draws a card and loses 1 life.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::BLOODGIFT_DEMON
};
