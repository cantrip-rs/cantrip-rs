use cantrip_api::*;
use cantrip_mechanics::{protection, suspend};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[suspend::ability(mana("{1}{W}"), "Suspend 3\u{2014}{1}{W}")],
    statics: &[protection::from::<{ Color::Black as u8 }>("Protection from black")],
    suspend: Some(SuspendDef { count: 3, cost: mana("{1}{W}") }),
    ..oracle::DUSKRIDER_PEREGRINE
};
