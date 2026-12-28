use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { spell: spell(&[targets::ATTACKING_OR_BLOCKING_CREATURE], effects::damage_first_target_then_scry::<2, 1>), ..oracle::PIERCING_LIGHT };
