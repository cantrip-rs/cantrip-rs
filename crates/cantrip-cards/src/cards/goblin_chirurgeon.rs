use cantrip_api::*;
use cantrip_mechanics::{behold, regenerate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(sacrifice(1, behold::goblin), regenerate::target_effect, "Sacrifice a Goblin: Regenerate target creature.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::GOBLIN_CHIRURGEON
};
