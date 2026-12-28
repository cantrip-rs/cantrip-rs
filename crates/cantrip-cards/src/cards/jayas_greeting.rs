use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effects::damage_first_target_then_scry::<3, 1>), ..oracle::JAYAS_GREETING };
