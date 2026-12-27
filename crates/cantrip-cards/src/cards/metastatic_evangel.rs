use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever another nontoken creature you control enters, proliferate" (CR 603.6a, 701.34a): the creature entering is never this one.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::another_nontoken_you_control_enters::<{ triggers::CREATURE_TYPE }>),
        effects::proliferate,
        "Whenever another nontoken creature you control enters, proliferate.",
    )],
    ..oracle::METASTATIC_EVANGEL
};
