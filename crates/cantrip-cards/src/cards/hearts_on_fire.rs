use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "One or two target creatures each get +2/+1 until end of turn" (CR 601.2c, 611.2a): one or two targets, each pumped if still legal.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(1, 2)], effects::targets_get::<2, 1>),
    ..oracle::HEARTS_ON_FIRE
};
