use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_WITH_POWER_4_OR_GREATER], effects::destroy_first_target_then_scry::<1>), ..oracle::VANQUISH_THE_FOUL };
