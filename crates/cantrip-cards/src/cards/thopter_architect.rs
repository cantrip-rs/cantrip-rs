use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::ARTIFACT_YOU_CONTROL_ENTERS};
use cantrip_oracle as oracle;

/// "Whenever an artifact you control enters, target creature gains flying until end of turn." (CR 603.2, 608.2b, 611.2a, 702.9b):
/// the target is chosen when the trigger goes on the stack; any creature may be chosen, this one included.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        ARTIFACT_YOU_CONTROL_ENTERS,
        effects::first_target_gains_flying,
        "Whenever an artifact you control enters, target creature gains flying until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::THOPTER_ARCHITECT
};
