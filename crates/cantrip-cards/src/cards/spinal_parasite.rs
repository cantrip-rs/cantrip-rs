use cantrip_api::*;
use cantrip_mechanics::{counters, sunburst, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(sunburst::enters),
    abilities: &[ability(
        remove_counters(CounterKind::PlusOne, 2),
        counters::remove_a_counter_from_target,
        "Remove two +1/+1 counters from this creature: Remove a counter from target permanent.",
    )
    .targets(&[targets::PERMANENT])],
    ..oracle::SPINAL_PARASITE
};
