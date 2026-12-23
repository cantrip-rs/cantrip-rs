use cantrip_api::*;
use cantrip_mechanics::{counters, extort, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        extort::EXTORT,
        ability(
            cost("{T}").and(cantrip_api::life(2)),
            counters::remove_a_counter_from_target,
            "{T}, Pay 2 life: Remove a counter from target nonland permanent.",
        )
        .targets(&[targets::NONLAND_PERMANENT]),
    ],
    ..oracle::THRULL_PARASITE
};
