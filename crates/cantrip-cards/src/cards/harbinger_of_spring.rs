use cantrip_api::*;
use cantrip_mechanics::{protection, soulshift};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[soulshift::trigger::<4>("Soulshift 4")],
    statics: &[protection::from_creatures_without::<{ Subtype::Spirit as u16 }>("Protection from non-Spirit creatures")],
    ..oracle::HARBINGER_OF_SPRING
};
