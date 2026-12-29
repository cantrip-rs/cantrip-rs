use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "This creature enters with X +1/+1 counters on it" (CR 614.1c, 122.1, 107.3m): the counters are the X it was cast with.
pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    ..oracle::IVY_ELEMENTAL
};
