use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

/// Grief Tyrant: "This creature enters with four -1/-1 counters on it" (CR 614.1c), and "When this creature dies, put a -1/-1 counter
/// on target creature for each -1/-1 counter on this creature" (CR 603.10a, 608.2h).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        effects::put_its_counters_of_kind_on_target::<{ CounterKind::MinusOne as usize }>,
        "When this creature dies, put a -1/-1 counter on target creature for each -1/-1 counter on this creature.",
    )
    .targets(&[targets::CREATURE])],
    enters: Some(effects::enters_with_minus_one_counters::<4>),
    ..oracle::GRIEF_TYRANT
};
