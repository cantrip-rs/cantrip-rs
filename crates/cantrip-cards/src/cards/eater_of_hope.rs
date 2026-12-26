use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{B}").and(sacrifice(1, targets::filters::another_creature)), regenerate::this_effect, "{B}, Sacrifice another creature: Regenerate this creature."),
        ability(
            cost("{2}{B}").and(sacrifice(2, targets::filters::another_creature)),
            effects::destroy_first_target,
            "{2}{B}, Sacrifice two other creatures: Destroy target creature.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::EATER_OF_HOPE
};
