use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Horsemanship" (CR 702.31b) and "This creature can't block." (CR 509.1a, 604.1): both keywords are set here.
pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::Horsemanship, Keyword::CantBlock]),
    ..oracle::YELLOW_SCARVES_CAVALRY
};
