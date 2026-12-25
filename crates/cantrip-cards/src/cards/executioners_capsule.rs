use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}{B}").and(TAP).and(SACRIFICE_THIS),
            effects::destroy_first_target,
            "{1}{B}, {T}, Sacrifice this artifact: Destroy target nonblack creature.",
        )
        .targets(&[targets::NONBLACK_CREATURE]),
    ],
    ..oracle::EXECUTIONERS_CAPSULE
};
