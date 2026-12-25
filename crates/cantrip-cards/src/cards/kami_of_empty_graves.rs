use cantrip_api::*;
use cantrip_mechanics::soulshift;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[soulshift::trigger::<3>("Soulshift 3")],
    ..oracle::KAMI_OF_EMPTY_GRAVES
};
