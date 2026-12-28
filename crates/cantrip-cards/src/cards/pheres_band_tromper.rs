use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Inspired — Whenever this creature becomes untapped, put a +1/+1 counter on it" (CR 603.2, 122.1): a counter on the ability's
/// source, and only while it is still the object that was on the battlefield (CR 400.7).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BECOMES_UNTAPPED,
        effects::plus_one_counter_on_this,
        "Inspired — Whenever this creature becomes untapped, put a +1/+1 counter on it.",
    )],
    ..oracle::PHERES_BAND_TROMPER
};
