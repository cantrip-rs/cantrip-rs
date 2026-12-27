use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever another nontoken artifact you control enters, proliferate" (CR 603.6a, 701.34a): the artifact entering is never this one.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::another_nontoken_you_control_enters::<{ triggers::ARTIFACT_TYPE }>),
        effects::proliferate,
        "Whenever another nontoken artifact you control enters, proliferate.",
    )],
    ..oracle::SURGE_CONDUCTOR
};
