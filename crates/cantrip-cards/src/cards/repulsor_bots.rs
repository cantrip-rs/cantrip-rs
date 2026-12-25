use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Return up to two other target artifacts and/or creatures to their owners' hands" (CR 608.2b): each target still legal returns.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::return_each_target_to_hand,
        "When this creature enters, return up to two other target artifacts and/or creatures to their owners' hands.",
    )
    .targets(&[target(targets::other_artifact_or_creature_filter).between(0, 2)])],
    ..oracle::REPULSOR_BOTS
};
