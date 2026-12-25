use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::ARTIFACT_YOU_CONTROL_ENTERS};
use cantrip_oracle as oracle;

/// "Whenever an artifact you control enters, this creature gains flying until end of turn." (CR 603.2, 611.2a, 702.9b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        ARTIFACT_YOU_CONTROL_ENTERS,
        effects::this_gains_flying,
        "Whenever an artifact you control enters, this creature gains flying until end of turn.",
    )],
    ..oracle::WELDFAST_WINGSMITH
};
