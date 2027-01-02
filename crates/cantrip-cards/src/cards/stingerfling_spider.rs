use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, you may destroy target creature with flying." (CR 603.6a, 701.8a): the "may" is asked as the trigger
/// resolves, and declining destroys nothing. Reach is a core keyword (CR 702.17).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::may_destroy_first_target,
        "When this creature enters, you may destroy target creature with flying.",
    )
    .targets(&[targets::CREATURE_WITH_FLYING])],
    ..oracle::STINGERFLING_SPIDER
};
