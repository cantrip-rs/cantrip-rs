use cantrip_api::*;
use cantrip_mechanics::{copy, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This artifact enters with three film counters on it" (CR 122.6, 614.1c).
    enters: Some(effects::enters_with_counters::<{ CounterKind::Film as usize }, 3>),
    abilities: &[ability(
        cost("{2}").and(TAP).and(remove_counters(CounterKind::Film, 1)),
        copy::copy_target_ability,
        "{2}, {T}, Remove a film counter from this artifact: Copy target activated or triggered ability you control. You may choose new targets for the copy.",
    )
    .targets(&[targets::YOUR_ACTIVATED_OR_TRIGGERED_ABILITY])],
    ..oracle::PETER_PARKERS_CAMERA
};
