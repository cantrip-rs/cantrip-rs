use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::you_get_energy::<3>, "When this creature enters, you get {E}{E}{E} (three energy counters).")],
    ..oracle::SAGE_OF_SHAILAS_CLAIM
};
