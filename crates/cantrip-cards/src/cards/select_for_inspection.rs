use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { spell: spell(&[targets::TAPPED_CREATURE], effects::return_first_target_to_hand_then_scry::<1>), ..oracle::SELECT_FOR_INSPECTION };
