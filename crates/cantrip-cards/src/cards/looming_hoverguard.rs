use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, put target artifact on top of its owner's library." (CR 603.1, 115.1, 400.2): mandatory; any
/// artifact on the battlefield, the Hoverguard's controller's own included.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::put_first_target_on_top_of_library, "When this creature enters, put target artifact on top of its owner's library.")
        .targets(&[targets::ARTIFACT])],
    ..oracle::LOOMING_HOVERGUARD
};
