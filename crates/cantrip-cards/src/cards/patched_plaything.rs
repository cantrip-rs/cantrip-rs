use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_counters_if_cast_from_your_hand::<{ CounterKind::MinusOne as usize }, 2>),
    ..oracle::PATCHED_PLAYTHING
};
