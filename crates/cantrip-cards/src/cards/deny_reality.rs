use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Cascade. Return target permanent to its owner's hand" (CR 400.3): the cascade trigger is put on the stack above the spell.
pub static CARD: CardDef = CardDef {
    abilities: &[triggers::CASCADE],
    spell: spell(&[targets::PERMANENT], effects::return_first_target_to_hand),
    ..oracle::DENY_REALITY
};
