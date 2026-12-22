use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

/// Servant of the Scale: it enters with a +1/+1 counter; "When this creature dies, put X +1/+1 counters on target creature you
/// control, where X is the number of +1/+1 counters on this creature" (CR 603.10a, 608.2h): its counters of other kinds are not counted.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        effects::put_its_counters_of_kind_on_target::<{ CounterKind::PlusOne as usize }>,
        "When this creature dies, put X +1/+1 counters on target creature you control, where X is the number of +1/+1 counters on this creature.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    enters: Some(effects::enters_with_plus_one_counters::<1>),
    ..oracle::SERVANT_OF_THE_SCALE
};
