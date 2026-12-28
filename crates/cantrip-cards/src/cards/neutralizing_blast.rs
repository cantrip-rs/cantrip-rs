use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target multicolored spell." (CR 105.2b, 701.6)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::MULTICOLORED_SPELL], effects::counter_first_target),
    ..oracle::NEUTRALIZING_BLAST
};
