use cantrip_api::*;
use cantrip_mechanics::modular;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(modular::enters::<2>),
    abilities: &[modular::TRIGGER],
    ..oracle::ARCBOUND_PROTOTYPE
};
