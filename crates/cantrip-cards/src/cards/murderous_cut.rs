use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature." (CR 701.8a); delve is the core's, read from the card's JSON (CR 702.66a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::destroy_first_target),
    ..oracle::MURDEROUS_CUT
};
