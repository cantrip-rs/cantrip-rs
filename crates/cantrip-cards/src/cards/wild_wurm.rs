use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, flip a coin. If you lose the flip, return this creature to its owner's hand." (CR 603.2,
/// 705.1, 400.3): the flip and the return are effects::flip_or_return_this_to_hand, shared with Scoria Wurm.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::flip_or_return_this_to_hand,
        "When this creature enters, flip a coin. If you lose the flip, return this creature to its owner's hand.",
    )],
    ..oracle::WILD_WURM
};
