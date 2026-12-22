use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, flip a coin. If you lose the flip, return this creature to its owner's hand." (CR 503.1,
/// 705.1, 400.3): the flip and the return are effects::flip_or_return_this_to_hand, shared with Wild Wurm.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        effects::flip_or_return_this_to_hand,
        "At the beginning of your upkeep, flip a coin. If you lose the flip, return this creature to its owner's hand.",
    )],
    ..oracle::SCORIA_WURM
};
