use cantrip_api::*;
use cantrip_mechanics::{protection, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[protection::from::<{ Color::White as u8 }>("Protection from white")],
    abilities: &[triggers::EXALTED],
    ..oracle::KNIGHT_OF_INFAMY
};
