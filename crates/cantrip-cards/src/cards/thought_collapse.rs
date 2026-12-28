use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target spell. Its controller mills three cards."
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], effects::counter_first_target_then_its_controller_mills::<3>),
    ..oracle::THOUGHT_COLLAPSE
};
