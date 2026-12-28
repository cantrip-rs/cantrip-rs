use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// Flying. When this creature dies, target player mills five cards (CR 700.4, 701.17a, 115.1).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, effects::target_player_mills::<5>, "When this creature dies, target player mills five cards.")
        .targets(&[targets::PLAYER])],
    ..oracle::MINDEYE_DRAKE
};
