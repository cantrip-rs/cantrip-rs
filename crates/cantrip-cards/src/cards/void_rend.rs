use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "This spell can't be countered." is the core keyword `CantBeCountered` in the content JSON (CR 101.2).
/// "Destroy target nonland permanent." (CR 701.8, 115.1)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLAND_PERMANENT], effects::destroy_first_target),
    ..oracle::VOID_REND
};
