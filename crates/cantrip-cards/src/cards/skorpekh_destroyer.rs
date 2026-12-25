use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::ARTIFACT_YOU_CONTROL_ENTERS};
use cantrip_oracle as oracle;

/// "Hyperphase Threshers — Whenever an artifact you control enters, this creature gains first strike until end of turn."
/// (CR 603.2, 611.2a, 702.7b). Deathtouch is printed on the card and comes from the JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        ARTIFACT_YOU_CONTROL_ENTERS,
        effects::this_gains_first_strike,
        "Hyperphase Threshers — Whenever an artifact you control enters, this creature gains first strike until end of turn.",
    )],
    ..oracle::SKORPEKH_DESTROYER
};
