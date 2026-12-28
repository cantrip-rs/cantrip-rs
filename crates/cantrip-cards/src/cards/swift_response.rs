use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target tapped creature." (CR 701.8a, 608.2b)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::TAPPED_CREATURE], effects::destroy_first_target),
    ..oracle::SWIFT_RESPONSE
};
