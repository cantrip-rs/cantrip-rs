use cantrip_api::*;
use cantrip_oracle as oracle;

// Characteristics only: "this creature can't be blocked" is the `CantBeBlocked` keyword in its content JSON.
pub static CARD: CardDef = CardDef { ..oracle::TRITON_SHORESTALKER };
