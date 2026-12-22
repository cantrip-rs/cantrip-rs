use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Staggershock deals 2 damage to any target." (CR 120.3, 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effects::damage_first_target::<2>),
    rebound: true,
    ..oracle::STAGGERSHOCK
};
