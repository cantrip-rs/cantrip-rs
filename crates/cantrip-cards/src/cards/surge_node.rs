use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This artifact enters with six charge counters on it." (CR 614.1c)
    enters: Some(effects::enters_with_counters::<{ CounterKind::Charge as usize }, 6>),
    // It may be its own target: the cost takes a counter, then one is put (the ruling).
    abilities: &[ability(
        cost("{1}").and(TAP).and(remove_counters(CounterKind::Charge, 1)),
        effects::charge_counters_on_target::<1>,
        "{1}, {T}, Remove a charge counter from this artifact: Put a charge counter on target artifact.",
    )
    .targets(&[targets::ARTIFACT])],
    ..oracle::SURGE_NODE
};
