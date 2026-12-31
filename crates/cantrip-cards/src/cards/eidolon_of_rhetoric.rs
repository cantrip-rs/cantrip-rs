use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Each player can't cast more than one spell each turn." (CR 101.2): the same limit as Rule of Law. The whole turn is looked at,
/// spells cast before this creature arrived included (the ruling), its own casting among them.
pub static CARD: CardDef = CardDef { cast_limit: 1, ..oracle::EIDOLON_OF_RHETORIC };
