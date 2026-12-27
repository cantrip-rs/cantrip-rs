use cantrip_api::*;
use cantrip_mechanics::protection;
use cantrip_oracle as oracle;

/// "Protection from blue and from black" is two protection abilities (CR 702.16g), so one static for each color. "This spell can't
/// be countered" is a keyword of the card data.
pub static CARD: CardDef = CardDef {
    statics: &[
        protection::from::<{ Color::Blue as u8 }>("Protection from blue"),
        protection::from::<{ Color::Black as u8 }>("Protection from black"),
    ],
    ..oracle::GREAT_SABLE_STAG
};
