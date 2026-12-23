use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

/// "This creature enters tapped." (CR 614.1d via `mana::enters_tapped`, which sets the entering object tapped).
pub static CARD: CardDef = CardDef { enters: Some(mana::enters_tapped), ..oracle::CUSTODIAN_OF_THE_TROVE };
