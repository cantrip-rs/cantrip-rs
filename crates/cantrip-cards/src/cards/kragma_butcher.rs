use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Inspired — Whenever this creature becomes untapped, it gets +2/+0 until end of turn" (CR 603.2, 611.2a): the ability's source
/// gets the bonus for the rest of the turn, and only while it is still on the battlefield.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BECOMES_UNTAPPED,
        effects::pump_self::<2, 0>,
        "Inspired — Whenever this creature becomes untapped, it gets +2/+0 until end of turn.",
    )],
    ..oracle::KRAGMA_BUTCHER
};
