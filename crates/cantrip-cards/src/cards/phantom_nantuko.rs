use cantrip_api::*;
use cantrip_mechanics::{effects, prevention};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counters::<2>),
    abilities: &[ability(TAP, effects::plus_one_counter_on_this, "{T}: Put a +1/+1 counter on this creature.")],
    preventions: &[prevention::ALL_DAMAGE_TO_THIS_AND_REMOVE_A_PLUS_ONE_COUNTER],
    ..oracle::PHANTOM_NANTUKO
};
