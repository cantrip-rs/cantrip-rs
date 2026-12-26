use cantrip_api::*;
use cantrip_oracle as oracle;

// Characteristics only: "This creature can't be blocked" (CantBeBlocked, CR 509.1b) and infect (CR 702.90) are the core's keywords,
// read from the card's JSON, and nothing else of its text is left to write.
pub static CARD: CardDef = CardDef { ..oracle::BLIGHTED_AGENT };
