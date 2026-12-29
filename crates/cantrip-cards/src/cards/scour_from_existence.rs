use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Exile target permanent." (CR 701.13a, 608.2b)
pub static CARD: CardDef = CardDef { spell: spell(&[targets::PERMANENT], effects::exile_first_target), ..oracle::SCOUR_FROM_EXISTENCE };
