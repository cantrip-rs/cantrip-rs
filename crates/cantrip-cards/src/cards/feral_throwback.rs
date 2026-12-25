use cantrip_api::*;
use cantrip_mechanics::{amplify, provoke};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(amplify::enters::<2>),
    abilities: &[provoke::TRIGGER],
    ..oracle::FERAL_THROWBACK
};
