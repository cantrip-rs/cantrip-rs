use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_WITH_TOUGHNESS_4_OR_GREATER], effects::destroy_first_target),
    ..oracle::SUNGOLD_BARRAGE
};
