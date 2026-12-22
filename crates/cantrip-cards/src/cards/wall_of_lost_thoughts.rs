use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, target player mills four cards." (CR 701.17a, 608.2b): the target may be any player, its
/// controller included; a player who is no longer a legal target as it resolves is not milled. Defender is on the card's JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::target_player_mills::<4>, "When this creature enters, target player mills four cards.")
        .targets(&[targets::PLAYER])],
    ..oracle::WALL_OF_LOST_THOUGHTS
};
