use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When enchanted permanent becomes tapped, destroy it." (CR 603.2c, 701.8a): the enchanted permanent is the subject of the
/// trigger, so it is the object destroyed; it may already be gone by the time the ability resolves, in which case nothing happens.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE_OR_LAND),
    abilities: &[triggered(
        triggers::ATTACHED_PERMANENT_BECOMES_TAPPED,
        effects::destroy_subject,
        "When enchanted permanent becomes tapped, destroy it.",
    )],
    ..oracle::BRINK_OF_DISASTER
};
