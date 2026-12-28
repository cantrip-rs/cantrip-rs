use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Kiss of Death deals 4 damage to target opponent or planeswalker. You gain 4 life": the damage and the life come from one
/// resolution (CR 120.3, 119.1), and the spell does not resolve at all if its only target is illegal (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT_OR_PLANESWALKER], |g, item| effects::damage_target_and_gain_life(g, item, 4, 4)),
    ..oracle::KISS_OF_DEATH
};
