use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{6}").and(TAP).and(SACRIFICE_THIS),
            effects::target_creature_gets::<-5, -5>,
            "{6}, {T}, Sacrifice this artifact: Target creature gets -5/-5 until end of turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::BLOODTALLOW_CANDLE
};
