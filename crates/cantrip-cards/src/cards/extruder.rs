use cantrip_api::*;
use cantrip_mechanics::{echo, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        echo!(cost("{4}"), "Echo {4} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)"),
        ability(sacrifice(1, targets::filters::artifact), effects::plus_one_counters_on_target::<1>, "Sacrifice an artifact: Put a +1/+1 counter on target creature.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::EXTRUDER
};
