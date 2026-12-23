use cantrip_api::*;
use cantrip_mechanics::{regenerate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{B}").and(sacrifice(1, targets::filters::creature)),
        regenerate::this_effect,
        "{1}{B}, Sacrifice a creature: Regenerate this creature.",
    )],
    ..oracle::WAKE_OF_VULTURES
};
