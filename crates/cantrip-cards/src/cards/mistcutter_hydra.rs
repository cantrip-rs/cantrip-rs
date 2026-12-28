use cantrip_api::*;
use cantrip_mechanics::{effects, protection};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    statics: &[protection::from::<{ Color::Blue as u8 }>("Protection from blue")],
    ..oracle::MISTCUTTER_HYDRA
};
