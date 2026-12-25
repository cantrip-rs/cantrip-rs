use cantrip_api::*;
use cantrip_mechanics::{attractions, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[attractions::visit(effects::creatures_you_control_get::<1, 0>, "Visit — Creatures you control get +1/+0 until end of turn.")],
    ..oracle::KIDDIE_COASTER
};
