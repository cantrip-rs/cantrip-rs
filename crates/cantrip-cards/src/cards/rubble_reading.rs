use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { spell: spell(&[targets::LAND], effects::destroy_first_target_then_scry::<2>), ..oracle::RUBBLE_READING };
