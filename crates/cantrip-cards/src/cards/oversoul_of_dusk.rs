use cantrip_api::*;
use cantrip_mechanics::protection;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        protection::from::<{ Color::Blue as u8 }>("Protection from blue"),
        protection::from::<{ Color::Black as u8 }>("Protection from black"),
        protection::from::<{ Color::Red as u8 }>("Protection from red"),
    ],
    ..oracle::OVERSOUL_OF_DUSK
};
