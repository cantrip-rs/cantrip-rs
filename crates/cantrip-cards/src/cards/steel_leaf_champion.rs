use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This creature can't be blocked by creatures with power 2 or less" (CR 509.1b): checked as blockers are declared, with the
    // power the blocker has then.
    keywords: Keywords::of(&[Keyword::CantBeBlockedByPowerTwoOrLess]),
    ..oracle::STEEL_LEAF_CHAMPION
};
