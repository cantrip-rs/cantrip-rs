use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Inspired — Whenever this creature becomes untapped, you gain 2 life" (CR 603.2, 119.3).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BECOMES_UNTAPPED,
        effects::gain_life_amount::<2>,
        "Inspired — Whenever this creature becomes untapped, you gain 2 life.",
    )],
    ..oracle::ORESKOS_SUN_GUIDE
};
