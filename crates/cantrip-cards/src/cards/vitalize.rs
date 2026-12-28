use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Untap all creatures you control." (CR 701.26b)
pub static CARD: CardDef = CardDef { spell: spell(&[], effects::untap_all_creatures_you_control), ..oracle::VITALIZE };
