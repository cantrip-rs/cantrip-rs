use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target artifact or land." (CR 701.8, 115.1): either kind of permanent, whoever controls it. "This spell can't be
/// countered" is the card's keyword (CR 101.2), not in this file.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_LAND], effects::destroy_first_target),
    ..oracle::WREAK_HAVOC
};
