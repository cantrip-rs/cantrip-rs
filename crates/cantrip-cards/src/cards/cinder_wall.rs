use cantrip_api::*;
use cantrip_mechanics::{delayed, triggers::THIS_BLOCKS};
use cantrip_oracle as oracle;

/// "When this creature blocks, destroy it at end of combat" (CR 509.3b, 603.7): the Wall itself is the object destroyed.
const TEXT: &str = "When this creature blocks, destroy it at end of combat.";

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_BLOCKS, delayed::at_end_of_combat_about_this, TEXT)],
    delayed: &[delayed::destroy_that_at_end_of_combat("Destroy it at end of combat.")],
    ..oracle::CINDER_WALL
};
