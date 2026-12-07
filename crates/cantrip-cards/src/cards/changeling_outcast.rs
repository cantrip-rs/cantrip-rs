use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // Changeling (CR 702.73a), "can't block" (CR 509.1b) and "can't be blocked" (CR 509.1b).
    keywords: Keywords::of(&[Keyword::Changeling, Keyword::CantBlock, Keyword::CantBeBlocked]),
    ..oracle::CHANGELING_OUTCAST
};
