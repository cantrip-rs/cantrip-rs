use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This creature can't block and can't be blocked." (CR 509.1b)
    keywords: Keywords::of(&[Keyword::CantBlock, Keyword::CantBeBlocked]),
    ..oracle::TORMENTED_SOUL
};
