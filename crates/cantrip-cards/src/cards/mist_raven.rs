use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, return target creature to its owner's hand." (CR 603.1, 400.3): the target is chosen as the
/// trigger goes on the stack; the creature may be the Raven itself or any other creature.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::return_first_target_to_hand, "When this creature enters, return target creature to its owner's hand.")
        .targets(&[targets::CREATURE])],
    ..oracle::MIST_RAVEN
};
