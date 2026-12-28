use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target blocking creature." (CR 509.1a, 701.8a, 608.2b)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::BLOCKING_CREATURE], effects::destroy_first_target),
    ..oracle::VANQUISH
};
