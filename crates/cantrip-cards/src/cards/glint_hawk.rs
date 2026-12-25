use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, sacrifice it unless you return an artifact you control to its owner's hand." (CR 603.1,
/// 118.12): the return is the payment. With no artifact, or the payment declined, the Hawk is sacrificed.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        |g, item| effects::sacrifice_this_unless_pay(g, item, Cost::return_to_hand(1, targets::filters::artifact)),
        "When this creature enters, sacrifice it unless you return an artifact you control to its owner's hand.",
    )],
    ..oracle::GLINT_HAWK
};
