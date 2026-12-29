use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target creature to its owner's hand. Surveil 1." (CR 400.3, 701.25).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::return_first_target_to_hand_then_surveil::<1>),
    ..oracle::UNEXPLAINED_DISAPPEARANCE
};
