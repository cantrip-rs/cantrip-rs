use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Exile target artifact. (CR 701.13a, 608.2b)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT], effects::exile_first_target),
    ..oracle::SHATTERING_BLOW
};
