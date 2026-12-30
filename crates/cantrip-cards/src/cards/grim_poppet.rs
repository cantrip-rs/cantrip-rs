use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "This creature enters with three -1/-1 counters on it." (CR 614.1c) and "Remove a -1/-1 counter from this creature: Put a
/// -1/-1 counter on another target creature." (CR 602.2b, 118.3, 122.1): the counter comes off this creature as the cost, and
/// "another" is any creature but this one.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        remove_counters(CounterKind::MinusOne, 1),
        effects::minus_one_counters_on_target::<1>,
        "Remove a -1/-1 counter from this creature: Put a -1/-1 counter on another target creature.",
    )
    .targets(&[targets::OTHER_CREATURE])],
    enters: Some(effects::enters_with_minus_one_counters::<3>),
    ..oracle::GRIM_POPPET
};
