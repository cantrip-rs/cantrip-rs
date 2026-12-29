use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target player loses 3 life and you gain 3 life." (CR 119.3). The gain does not depend on the loss, and a target that is
/// no longer legal makes the whole spell fizzle (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::target_player_loses_n_life_you_gain_n::<3>),
    ..oracle::SOVEREIGNS_BITE
};
