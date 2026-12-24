use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your end step, this creature phases out." (CR 702.26b, 513.1): the trigger is the controller's
/// own end step, and phasing out is the shared `this_phases_out`.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        effects::this_phases_out,
        "At the beginning of your end step, this creature phases out.",
    )],
    ..oracle::CRYSTAL_GOLEM
};
