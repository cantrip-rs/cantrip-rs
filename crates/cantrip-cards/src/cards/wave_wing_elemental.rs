use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn." (CR 603.2, 611.2a): the pump is
/// on this creature as the trigger resolves, through the shared `effects::this_gets`.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::LANDFALL,
        effects::this_gets::<2, 2>,
        "Landfall \u{2014} Whenever a land you control enters, this creature gets +2/+2 until end of turn.",
    )],
    ..oracle::WAVE_WING_ELEMENTAL
};
