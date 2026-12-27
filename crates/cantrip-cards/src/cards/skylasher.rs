use cantrip_api::*;
use cantrip_mechanics::protection;
use cantrip_oracle as oracle;

/// "Reach, protection from blue" (CR 702.16a): the protection is one static, as Great Sable Stag prints it. Flash, Reach and "This
/// spell can't be countered" are keywords the JSON carries.
pub static CARD: CardDef = CardDef {
    statics: &[protection::from::<{ Color::Blue as u8 }>("Protection from blue")],
    ..oracle::SKYLASHER
};
