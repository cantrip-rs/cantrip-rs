use cantrip_api::*;
use cantrip_mechanics::{effects, protection};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This creature enters with X +1/+1 counters on it." (CR 614.1c, 107.3m)
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    statics: &[protection::from_multicolored("Protection from multicolored")],
    ..oracle::STONECOIL_SERPENT
};
