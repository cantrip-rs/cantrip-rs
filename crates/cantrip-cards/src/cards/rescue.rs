use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target permanent you control to its owner's hand." (CR 400.3, 115.1): any permanent you control, lands included.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT_YOU_CONTROL], effects::return_first_target_to_hand),
    ..oracle::RESCUE
};
