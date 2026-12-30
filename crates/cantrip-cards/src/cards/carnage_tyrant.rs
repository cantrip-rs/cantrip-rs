// Characteristics only: "can't be countered", trample and hexproof are read from the card's JSON.
use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { ..oracle::CARNAGE_TYRANT };
