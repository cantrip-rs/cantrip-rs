use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(1, 2)], effects::plus_one_counter_on_each_target),
    ways: &[flashback::way(cost("{3}{W}"), "Flashback {3}{W}")],
    ..oracle::PREDICTIVE_PREPARATIONS
};
