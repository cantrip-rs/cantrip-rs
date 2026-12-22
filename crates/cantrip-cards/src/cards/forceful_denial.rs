use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Cascade. Counter target spell" (CR 701.6a): cascade resolves first, above the spell, so its cast resolves before the counter.
pub static CARD: CardDef = CardDef {
    abilities: &[triggers::CASCADE],
    spell: spell(&[targets::SPELL], effects::counter_first_target),
    ..oracle::FORCEFUL_DENIAL
};
