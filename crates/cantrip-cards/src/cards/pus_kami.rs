use cantrip_api::*;
use cantrip_mechanics::{effects, soulshift, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{B}").and(SACRIFICE_THIS),
            effects::destroy_first_target,
            "{B}, Sacrifice this creature: Destroy target nonblack creature.",
        )
        .targets(&[targets::NONBLACK_CREATURE]),
        soulshift::trigger::<6>("Soulshift 6"),
    ],
    ..oracle::PUS_KAMI
};
