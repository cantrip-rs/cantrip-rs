use cantrip_api::*;
use cantrip_mechanics::protection;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        protection::from::<{ Color::Blue as u8 }>("Protection from blue"),
    ],
    abilities: &[
        triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)"),
    ],
    ..oracle::BLOATED_TOAD
};
