use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(targets::creature_with_toughness_at_most::<3>)], effects::destroy_first_target),
    ways: &[flashback::way(cost("{5}{R}"), "Flashback {5}{R}")],
    ..oracle::STRANGLING_SOOT
};
