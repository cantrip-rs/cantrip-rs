use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets_and_gains_trample::<2, 2>),
    ways: &[flashback::way(cost("{2}{G}{G}"), "Flashback {2}{G}{G}")],
    ..oracle::SYLVAN_MIGHT
};
