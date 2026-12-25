use cantrip_api::*;
use cantrip_mechanics::{effects, graft::graft};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_a_counter::<{ CounterKind::PlusOne as usize }>),
    abilities: &[graft("Graft 1 (This creature enters with a +1/+1 counter on it. Whenever another creature enters, you may move a +1/+1 counter from this creature onto it.)")],
    ..oracle::SIMIC_INITIATE
};
