use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target land or nonblack creature." (CR 115.1, 701.8).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::LAND_OR_NONBLACK_CREATURE], effects::destroy_first_target),
    ..oracle::STREAM_OF_ACID
};
