use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target player mills half their library, rounded down." (CR 701.17a, 107.1a): `effects::target_player_mills_half_rounded_down`.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::target_player_mills_half_rounded_down),
    ..oracle::TRAUMATIZE
};
