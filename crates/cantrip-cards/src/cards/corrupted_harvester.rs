use cantrip_api::*;
use cantrip_mechanics::{regenerate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{B}").and(sacrifice(1, targets::filters::creature)),
        regenerate::this_effect,
        "{B}, Sacrifice a creature: Regenerate this creature.",
    )],
    ..oracle::CORRUPTED_HARVESTER
};
