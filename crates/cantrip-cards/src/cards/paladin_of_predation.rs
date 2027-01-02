use cantrip_api::*;
use cantrip_oracle as oracle;

/// Toxic 6 is a core keyword read from its characteristics.
pub static CARD: CardDef = CardDef {
    // "This creature can't be blocked by creatures with power 2 or less" (CR 509.1b): checked as blockers are declared, with the
    // power the blocker has then; one already blocking stays (CR 509.1h, the ruling).
    keywords: Keywords::of(&[Keyword::CantBeBlockedByPowerTwoOrLess]),
    ..oracle::PALADIN_OF_PREDATION
};
