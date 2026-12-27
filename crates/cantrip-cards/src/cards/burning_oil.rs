use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ATTACKING_OR_BLOCKING_CREATURE], effects::damage_first_target::<3>),
    ways: &[flashback::way(cost("{3}{W}"), "Flashback {3}{W}")],
    ..oracle::BURNING_OIL
};
