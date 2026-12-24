use cantrip_api::*;
use cantrip_mechanics::soulshift;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[soulshift::trigger::<8>("Soulshift 8")],
    ..oracle::BODY_OF_JUKAI
};
