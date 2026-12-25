use cantrip_api::*;
use cantrip_mechanics::{delayed, triggers::THIS_ATTACKS_OR_BLOCKS};
use cantrip_oracle as oracle;

/// "When this creature attacks or blocks, destroy it at end of combat" (CR 508.1, 509.3b, 603.7): the Guard itself is destroyed.
const TEXT: &str = "When this creature attacks or blocks, destroy it at end of combat.";

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ATTACKS_OR_BLOCKS, delayed::at_end_of_combat_about_this, TEXT)],
    delayed: &[delayed::destroy_that_at_end_of_combat("Destroy it at end of combat.")],
    ..oracle::CEREMONIAL_GUARD
};
