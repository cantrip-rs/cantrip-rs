// Characteristics only: hexproof and "can't be blocked" are read from the card's JSON.
use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { ..oracle::INVISIBLE_STALKER };
