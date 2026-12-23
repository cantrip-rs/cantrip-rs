use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target player's life total becomes 20" (CR 119.5): `effects::target_player_life_total_becomes` (they gain or lose the difference).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::target_player_life_total_becomes::<20>),
    ..oracle::BLESSED_WIND
};
