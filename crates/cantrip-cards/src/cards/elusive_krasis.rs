use cantrip_api::*;
use cantrip_mechanics::evolve;
use cantrip_oracle as oracle;

/// "This creature can't be blocked" is printed as its keyword; evolve is the ability it adds.
pub static CARD: CardDef = CardDef { abilities: &[evolve::EVOLVE], ..oracle::ELUSIVE_KRASIS };
