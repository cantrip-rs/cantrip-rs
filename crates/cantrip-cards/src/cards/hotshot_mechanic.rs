use cantrip_api::*;
use cantrip_oracle as oracle;

// Characteristics only: crewing as though its power were 2 greater is the core's, read from the card's JSON.
pub static CARD: CardDef = CardDef { ..oracle::HOTSHOT_MECHANIC };
