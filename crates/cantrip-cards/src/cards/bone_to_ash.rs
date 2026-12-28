use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_SPELL], effects::counter_first_target_then_draw),
    ..oracle::BONE_TO_ASH
};
