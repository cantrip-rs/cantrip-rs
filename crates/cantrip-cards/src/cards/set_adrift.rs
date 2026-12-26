use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Put target nonland permanent on top of its owner's library." Delve is the core's (CR 702.66a); the target's owner draws it
/// again (CR 400.7).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLAND_PERMANENT], effects::put_first_target_on_top_of_library),
    ..oracle::SET_ADRIFT
};
