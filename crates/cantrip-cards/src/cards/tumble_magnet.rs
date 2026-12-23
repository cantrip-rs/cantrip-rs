use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_counters::<{ CounterKind::Charge as usize }, 3>),
    abilities: &[ability(
        TAP.and(remove_counters(CounterKind::Charge, 1)),
        effects::tap_targets,
        "{T}, Remove a charge counter from this artifact: Tap target artifact or creature.",
    )
    .targets(&[targets::ARTIFACT_OR_CREATURE])],
    ..oracle::TUMBLE_MAGNET
};
