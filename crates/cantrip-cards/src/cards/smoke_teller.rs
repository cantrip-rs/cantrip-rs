use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{U}"), effects::look_at_first_target, "{1}{U}: Look at target face-down creature.").targets(&[targets::FACE_DOWN_CREATURE])],
    ..oracle::SMOKE_TELLER
};
