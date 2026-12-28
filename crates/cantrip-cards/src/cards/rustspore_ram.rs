use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, destroy target Equipment." (CR 603.6a, 701.8).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::destroy_first_target, "When this creature enters, destroy target Equipment.").targets(&[targets::EQUIPMENT])],
    ..oracle::RUSTSPORE_RAM
};
