use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, you may return another target creature you control to its owner's hand." (CR 603.1, 115.1,
/// 608.2b): the target is chosen as the trigger goes on the stack; the "may" is asked as it resolves, and only if the target is
/// still legal.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::may_return_first_target_to_hand,
        "When this creature enters, you may return another target creature you control to its owner's hand.",
    )
    .targets(&[targets::OTHER_CREATURE_YOU_CONTROL])],
    ..oracle::DEPUTY_OF_ACQUITTALS
};
