use cantrip_api::*;
use cantrip_oracle as oracle;

// Characteristics only: "This spell can't be countered" (CantBeCountered, CR 101.2) and reach, vigilance, deathtouch, hexproof
// and haste are the core's, read from the card's JSON, and nothing else of its text is left to write.
pub static CARD: CardDef = CardDef { ..oracle::HIT_MONKEY };
