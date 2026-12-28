use cantrip_api::*;
use cantrip_mechanics::{effects, morph, protection};
use cantrip_oracle as oracle;

/// "This spell can't be countered", flying and trample are keywords of the card data. Protection from white and from blue is
/// two protection abilities (CR 702.16g). A face-down spell has none of them (CR 708.2a).
pub static CARD: CardDef = CardDef {
    statics: &[
        protection::from::<{ Color::White as u8 }>("Protection from white"),
        protection::from::<{ Color::Blue as u8 }>("Protection from blue"),
    ],
    abilities: &[ability(cost("{R}"), effects::this_gets::<1, 0>, "{R}: Akroma gets +1/+0 until end of turn.")],
    ways: &[morph::way(Cost::mana(mana("{3}{R}{R}{R}")), "Morph {3}{R}{R}{R}")],
    ..oracle::AKROMA_ANGEL_OF_FURY
};
