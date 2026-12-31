use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Ghave enters with five +1/+1 counters on it." (CR 614.1c, 122.1): the counters are put on as it enters.
pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counters::<5>),
    abilities: &[
        // Only +1/+1 counters pay it, from any creature you control (CR 118.3, 122.1).
        ability(
            cost("{1}").and(remove_kind_counters_among(CounterKind::PlusOne, 1, targets::filters::creature)),
            tokens::create_a_saproling,
            "{1}, Remove a +1/+1 counter from a creature you control: Create a 1/1 green Saproling creature token.",
        ),
        ability(
            cost("{1}").and(sacrifice(1, targets::filters::creature)),
            effects::plus_one_counter_on_target,
            "{1}, Sacrifice a creature: Put a +1/+1 counter on target creature.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::GHAVE_GURU_OF_SPORES
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
