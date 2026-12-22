use cantrip_api::*;
use cantrip_mechanics::{effects::may_return_first_target_to_hand, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When Sun Ce enters, you may return target creature to its owner's hand" (CR 603.1): the target is any creature, including
/// one its controller owns, and the choice to return is made on resolution.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        may_return_first_target_to_hand,
        "When Sun Ce enters, you may return target creature to its owner's hand.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::SUN_CE_YOUNG_CONQUERER
};
