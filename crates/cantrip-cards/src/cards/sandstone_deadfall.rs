use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            TAP.and(sacrifice(2, targets::filters::land)).and(SACRIFICE_THIS),
            effects::destroy_first_target,
            "{T}, Sacrifice two lands and this artifact: Destroy target attacking creature.",
        )
        .targets(&[targets::ATTACKING_CREATURE]),
    ],
    ..oracle::SANDSTONE_DEADFALL
};
