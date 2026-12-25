use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, put target creature on top of its owner's library." (CR 603.1, 115.1, 400.2): the target is
/// chosen as the trigger goes on the stack; the creature may be the Dismisser itself or any other creature.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::put_first_target_on_top_of_library, "When this creature enters, put target creature on top of its owner's library.")
        .targets(&[targets::CREATURE])],
    ..oracle::VEDALKEN_DISMISSER
};
