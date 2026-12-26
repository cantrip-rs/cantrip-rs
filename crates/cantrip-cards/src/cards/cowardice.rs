use cantrip_api::*;
use cantrip_mechanics::{delayed, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature becomes the target of a spell or ability, return that creature to its owner's hand." (CR 115.1, 603.2c,
/// 400.3): the return is not optional, and it resolves before the spell or ability that targeted the creature, so that spell or
/// ability no longer has it as a legal target (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::A_CREATURE_BECOMES_THE_TARGET,
        delayed::return_subject_to_hand,
        "Whenever a creature becomes the target of a spell or ability, return that creature to its owner's hand.",
    )],
    ..oracle::COWARDICE
};
