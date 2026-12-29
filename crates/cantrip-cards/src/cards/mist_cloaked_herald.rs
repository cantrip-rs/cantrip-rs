use cantrip_api::*;
use cantrip_oracle as oracle;

// Characteristics only: "can't be blocked" is the CantBeBlocked keyword its JSON gives it.
pub static CARD: CardDef = CardDef { ..oracle::MIST_CLOAKED_HERALD };
