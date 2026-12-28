use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "This spell can't be countered." is the card's own keyword (CantBeCountered); its one effect counters target spell.
pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], effects::counter_first_target), ..oracle::LAST_WORD };
