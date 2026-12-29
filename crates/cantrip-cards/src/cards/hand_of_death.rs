use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target nonblack creature." (CR 701.8a, 105.2, 608.2b)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONBLACK_CREATURE], effects::destroy_first_target),
    ..oracle::HAND_OF_DEATH
};
