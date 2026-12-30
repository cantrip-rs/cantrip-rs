use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 2)], effects::untap_targets_and_they_each_get::<2, 2>),
    ..oracle::SYNCHRONIZED_STRIKE
};
