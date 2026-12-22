use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// The Adventure, Usher to Safety: "Return target permanent you control to its owner's hand." (CR 400.7)
pub static USHER_TO_SAFETY_CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT_YOU_CONTROL], effects::return_first_target_to_hand),
    ..oracle::USHER_TO_SAFETY
};

pub static CARD: CardDef = CardDef {
    adventure: Some(&USHER_TO_SAFETY_CARD),
    ..oracle::SHEPHERD_OF_THE_FLOCK
};

pub static EXTRA: &[&CardDef] = &[&USHER_TO_SAFETY_CARD];
