use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::put_counters_on_target::<{ CounterKind::MinusOne as usize }, 3>,
        "When this creature enters, put three -1/-1 counters on target creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::SKINRENDER
};
