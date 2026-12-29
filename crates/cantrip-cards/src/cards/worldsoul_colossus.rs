use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "This creature enters with X +1/+1 counters on it." (CR 107.3, 122.1): Genesis Hydra's and Wildwood Scourge's replacement.
pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    ..oracle::WORLDSOUL_COLOSSUS
};
