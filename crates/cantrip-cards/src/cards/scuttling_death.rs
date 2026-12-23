use cantrip_api::*;
use cantrip_mechanics::{effects, soulshift, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            SACRIFICE_THIS,
            effects::target_creature_gets::<-1, -1>,
            "Sacrifice this creature: Target creature gets -1/-1 until end of turn.",
        )
        .targets(&[targets::CREATURE]),
        soulshift::trigger::<4>("Soulshift 4"),
    ],
    ..oracle::SCUTTLING_DEATH
};
