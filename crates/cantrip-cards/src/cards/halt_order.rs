use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target artifact spell. Draw a card." (CR 115.1, 121.1, 608.2b): drawn only while the spell is a legal target.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_SPELL], effects::counter_first_target_then_draw),
    ..oracle::HALT_ORDER
};
