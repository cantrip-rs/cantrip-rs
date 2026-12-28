use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target noncreature permanent." (CR 701.8a, 608.2b)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONCREATURE_PERMANENT], effects::destroy_first_target),
    ..oracle::BRAMBLECRUSH
};
