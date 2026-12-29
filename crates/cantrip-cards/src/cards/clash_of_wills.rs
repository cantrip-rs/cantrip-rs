use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target spell unless its controller pays {X}." (CR 118.12, 601.2b): X is the value chosen for this spell.
pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], effects::counter_first_target_unless_pays_x), ..oracle::CLASH_OF_WILLS };
