use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT, targets::CREATURE, targets::ENCHANTMENT, targets::LAND], effects::destroy_each_target),
    ..oracle::DECIMATE
};
