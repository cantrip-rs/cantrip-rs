use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_LEAVES;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_a_counter::<{ CounterKind::PlusOne as usize }>),
    abilities: &[triggered(
        THIS_LEAVES,
        // Only its +1/+1 counters, as it last was on the battlefield (CR 603.10a, 608.2h); the Captain, already gone as the target is
        // chosen, is never a choice (CR 603.3d).
        effects::put_its_counters_of_kind_on_target::<{ CounterKind::PlusOne as usize }>,
        "When this creature leaves the battlefield, put its +1/+1 counters on target creature you control.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::SELFLESS_POLICE_CAPTAIN
};
