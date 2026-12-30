use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, destroy target nonblack creature." (CR 603.2, 701.8, 105.2): the trigger goes on the stack with its
/// target chosen as it is put there; a regeneration shield can save the creature.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::destroy_first_target, "When this creature enters, destroy target nonblack creature.")
        .targets(&[targets::NONBLACK_CREATURE])],
    ..oracle::DAKMOR_LANCER
};
