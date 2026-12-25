use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Each player can't cast more than one spell each turn." (CR 101.2.) The same limit as High Noon.
pub static CARD: CardDef = CardDef { cast_limit: 1, ..oracle::ARCANE_LABORATORY };
