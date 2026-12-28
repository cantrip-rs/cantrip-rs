use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER_OR_PLANESWALKER], effects::damage_first_target::<5>), ..oracle::LAVA_AXE };
