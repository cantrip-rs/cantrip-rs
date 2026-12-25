use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{W}"), effects::look_at_first_target, "{2}{W}: Look at target face-down creature.").targets(&[targets::FACE_DOWN_CREATURE])],
    ..oracle::AVEN_SOULGAZER
};
