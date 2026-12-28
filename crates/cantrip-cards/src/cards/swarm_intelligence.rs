use cantrip_api::*;
use cantrip_mechanics::{copy, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast an instant or sorcery spell, you may copy that spell. You may choose new targets for the copy" (CR 707.10,
/// 603.1): the controller decides as the trigger resolves whether to copy, and a spell another player casts does not count.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::INSTANT_OR_SORCERY_YOU_CAST,
        copy::may_copy_the_cast_spell,
        "Whenever you cast an instant or sorcery spell, you may copy that spell. You may choose new targets for the copy.",
    )],
    ..oracle::SWARM_INTELLIGENCE
};
