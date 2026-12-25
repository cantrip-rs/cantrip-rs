use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a kicked spell, scry 2" (CR 701.22a, 603.2).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_KICKED_SPELL,
        effects::scry_two,
        "Whenever you cast a kicked spell, scry 2.",
    )],
    ..oracle::MERFOLK_FALCONER
};
