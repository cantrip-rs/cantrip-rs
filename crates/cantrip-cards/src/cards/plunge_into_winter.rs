use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.optional()], effects::tap_targets_then_scry_and_draw::<1>),
    ..oracle::PLUNGE_INTO_WINTER
};
