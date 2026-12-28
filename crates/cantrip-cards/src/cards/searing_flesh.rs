use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Searing Flesh deals 7 damage to target opponent or planeswalker." (CR 120.3)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT_OR_PLANESWALKER], effects::damage_first_target::<7>),
    ..oracle::SEARING_FLESH
};
