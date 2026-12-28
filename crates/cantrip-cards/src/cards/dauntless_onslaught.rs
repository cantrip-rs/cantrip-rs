use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Up to two target creatures each get +2/+2 until end of turn" (CR 601.2c, 611.2a): zero to two targets, each pumped if still legal.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 2)], effects::targets_get::<2, 2>),
    ..oracle::DAUNTLESS_ONSLAUGHT
};
