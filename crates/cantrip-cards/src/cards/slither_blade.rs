use cantrip_api::*;
use cantrip_oracle as oracle;

// Characteristics only: "This creature can't be blocked" (CR 509.1b) is a core keyword of the card (`CantBeBlocked`), so nothing
// is left to write.
pub static CARD: CardDef = CardDef { ..oracle::SLITHER_BLADE };
