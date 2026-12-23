use cantrip_api::*;
use cantrip_mechanics::soulshift;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[soulshift::trigger::<5>("Soulshift 5")],
    ..oracle::KAMI_OF_THE_PALACE_FIELDS
};
