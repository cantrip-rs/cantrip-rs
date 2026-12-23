use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counters::<2>),
    abilities: &[
        ability(cost("{2}").and(remove_counters(CounterKind::PlusOne, 1)), effects::plus_one_counters_on_target::<1>,
            "{2}, Remove a +1/+1 counter from this creature: Put a +1/+1 counter on target creature.")
            .targets(&[targets::CREATURE]),
        ability(remove_counters(CounterKind::PlusOne, 1), effects::gain_life_amount::<2>,
            "Remove a +1/+1 counter from this creature: You gain 2 life."),
    ],
    ..oracle::SPIKE_FEEDER
};
