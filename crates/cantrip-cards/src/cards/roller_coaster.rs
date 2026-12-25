use cantrip_api::*;
use cantrip_mechanics::{attractions, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[attractions::visit(effects::creatures_you_control_get::<2, 0>, "Visit — Creatures you control get +2/+0 until end of turn.")],
    ..oracle::ROLLER_COASTER
};
