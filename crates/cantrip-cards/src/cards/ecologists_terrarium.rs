use cantrip_api::*;
use cantrip_mechanics::{effects, lands::ENTERS_MAY_FETCH_BASIC_TO_HAND, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ENTERS_MAY_FETCH_BASIC_TO_HAND,
        ability(
            cost("{2}, {T}").and(SACRIFICE_THIS),
            effects::plus_one_counters_on_target::<1>,
            "{2}, {T}, Sacrifice this artifact: Put a +1/+1 counter on target creature. Activate only as a sorcery.",
        )
        .sorcery_speed()
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::ECOLOGISTS_TERRARIUM
};
