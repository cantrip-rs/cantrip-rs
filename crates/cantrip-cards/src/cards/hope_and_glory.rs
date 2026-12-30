use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(2, 2)], effects::untap_targets_and_they_each_get::<1, 1>),
    ..oracle::HOPE_AND_GLORY
};
