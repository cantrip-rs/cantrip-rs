use cantrip_api::*;
use cantrip_oracle as oracle;

// Characteristics only: "This creature can't be blocked." is the content JSON's keyword.
pub static CARD: CardDef = CardDef { ..oracle::PHANTOM_NINJA };
