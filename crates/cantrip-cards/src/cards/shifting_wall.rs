use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "This creature enters with X +1/+1 counters on it." (CR 614.1c): X is the value paid for {X} as it is cast.
pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    ..oracle::SHIFTING_WALL
};
