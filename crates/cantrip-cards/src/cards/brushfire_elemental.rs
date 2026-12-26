use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::LANDFALL};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Haste" is printed; "This creature can't be blocked by creatures with power 2 or less" (CR 509.1b), checked as blockers are
    // declared, with the power the blocker has then. Haste is listed again because this field replaces the printed keywords.
    keywords: Keywords::of(&[Keyword::Haste, Keyword::CantBeBlockedByPowerTwoOrLess]),
    abilities: &[triggered(
        LANDFALL,
        effects::this_gets::<2, 2>,
        "Landfall \u{2014} Whenever a land you control enters, this creature gets +2/+2 until end of turn.",
    )],
    ..oracle::BRUSHFIRE_ELEMENTAL
};
