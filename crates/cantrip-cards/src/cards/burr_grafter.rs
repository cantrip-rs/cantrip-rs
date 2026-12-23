use cantrip_api::*;
use cantrip_mechanics::{effects, soulshift, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            SACRIFICE_THIS,
            effects::target_creature_gets::<2, 2>,
            "Sacrifice this creature: Target creature gets +2/+2 until end of turn.",
        )
        .targets(&[targets::CREATURE]),
        soulshift::trigger::<3>("Soulshift 3"),
    ],
    ..oracle::BURR_GRAFTER
};
