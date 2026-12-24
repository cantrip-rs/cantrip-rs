use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target player mills five cards." (CR 701.17a): the target player's top five cards go to the graveyard
/// (`effects::target_player_mills`).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::target_player_mills::<5>),
    ..oracle::TOME_SCOUR
};
