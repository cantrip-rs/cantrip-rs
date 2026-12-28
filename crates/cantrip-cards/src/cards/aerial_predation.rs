use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_WITH_FLYING], effects::destroy_first_target_and_gain_life::<2>),
    ..oracle::AERIAL_PREDATION
};
