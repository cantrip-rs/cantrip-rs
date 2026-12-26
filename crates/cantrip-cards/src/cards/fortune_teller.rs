use cantrip_api::*;
use cantrip_mechanics::{attractions, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[attractions::visit(effects::scry_one, "Visit — Scry 1.")],
    ..oracle::FORTUNE_TELLER
};
