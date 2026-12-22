use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::{THIS_DIES, this_has_counters};
use cantrip_oracle as oracle;

/// Iron Apprentice: it enters with a +1/+1 counter; "When this creature dies, if it had counters on it, put those counters on target
/// creature you control" (CR 122.6, 603.10a). The counters are those it had as it last was on the battlefield (CR 608.2h).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        effects::put_its_counters_on_target,
        "When this creature dies, if it had counters on it, put those counters on target creature you control.",
    )
    .condition(this_has_counters)
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    enters: Some(effects::enters_with_plus_one_counters::<1>),
    ..oracle::IRON_APPRENTICE
};
