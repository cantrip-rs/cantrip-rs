use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "When this creature enters, return target creature to its owner's hand." (CR 603.2, 115.1): any creature, this one included,
/// so with no other creature it has only itself to return.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::return_first_target_to_hand, "When this creature enters, return target creature to its owner's hand.")
        .targets(&[targets::CREATURE])],
    ..oracle::AETHER_ADEPT
};
