use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "This creature enters with three oil counters on it" (CR 614.1c, 122.1), then "{T}, Remove an oil counter from this creature:
/// Scry 1" (CR 701.22a): the counter is a cost.
pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_counters::<{ CounterKind::Oil as usize }, 3>),
    abilities: &[ability(
        TAP.and(remove_counters(CounterKind::Oil, 1)),
        effects::scry_one,
        "{T}, Remove an oil counter from this creature: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)",
    )],
    ..oracle::GLISTENER_SEER
};
