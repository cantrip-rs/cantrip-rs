use cantrip_api::*;
use cantrip_mechanics::{regenerate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        sacrifice(1, targets::filters::another_creature),
        regenerate::this_effect,
        "Sacrifice another creature: Regenerate this creature.",
    )],
    ..oracle::VAMPIRE_WARLORD
};
