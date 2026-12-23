use cantrip_api::*;
use cantrip_mechanics::soulshift;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[soulshift::trigger::<7>("Soulshift 7")],
    ..oracle::THOUSAND_LEGGED_KAMI
};
