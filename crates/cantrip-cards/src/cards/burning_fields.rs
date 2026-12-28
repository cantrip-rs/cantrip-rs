use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Burning Fields deals 5 damage to target opponent or planeswalker." (CR 120.3)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT_OR_PLANESWALKER], effects::damage_first_target::<5>),
    ..oracle::BURNING_FIELDS
};
