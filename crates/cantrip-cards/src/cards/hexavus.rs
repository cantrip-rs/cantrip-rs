use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counters::<6>),
    abilities: &[
        ability(
            cost("{1}").and(remove_counters(CounterKind::PlusOne, 1)),
            effects::put_counters_on_target::<{ CounterKind::Flying as usize }, 1>,
            "{1}, Remove a +1/+1 counter from this creature: Put a flying counter on another target creature.",
        )
        .targets(&[targets::OTHER_CREATURE]),
        // "Remove a counter from another creature you control" (CR 118.3): a counter of any kind, on a creature the cost's
        // controller controls, this creature excluded.
        ability(
            cost("{1}").and(remove_counters_among(1, targets::filters::another_creature)),
            effects::plus_one_counter_on_this,
            "{1}, Remove a counter from another creature you control: Put a +1/+1 counter on this creature.",
        ),
    ],
    ..oracle::HEXAVUS
};
