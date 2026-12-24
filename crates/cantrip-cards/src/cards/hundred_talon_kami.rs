use cantrip_api::*;
use cantrip_mechanics::soulshift;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[soulshift::trigger::<4>("Soulshift 4")],
    ..oracle::HUNDRED_TALON_KAMI
};
