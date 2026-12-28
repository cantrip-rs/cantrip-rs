use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Both targets are dealt their 2 damage together, each only if it is still legal (CR 120.2, 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE, targets::PLAYER_OR_PLANESWALKER], effects::damage_first_two_targets::<2, 2>),
    ..oracle::LUNGE
};
