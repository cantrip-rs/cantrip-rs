use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

/// "Target player mills three cards." (CR 701.17a, 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::target_player_mills::<3>),
    ways: &[flashback::way(cost("{1}{U}"), "Flashback {1}{U}")],
    ..oracle::DREAM_TWIST
};
