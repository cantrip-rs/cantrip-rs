use cantrip_api::*;
use cantrip_mechanics::{delayed, triggers};
use cantrip_oracle as oracle;

const TEXT: &str = "When this creature blocks, return it to its owner's hand at end of combat.";

pub static CARD: CardDef = CardDef {
    // "When this creature blocks, return it to its owner's hand at end of combat." (CR 509.3a, 603.7): the delayed ability is
    // about this Wall as it is now, so one that has left and come back stays (CR 400.7).
    abilities: &[triggered(triggers::THIS_BLOCKS, delayed::at_end_of_combat_about_this, TEXT)],
    delayed: &[delayed_trigger(delayed::return_subject_to_hand, TEXT)],
    ..oracle::WALL_OF_JUNK
};
