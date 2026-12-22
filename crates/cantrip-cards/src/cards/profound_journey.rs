use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target permanent card from your graveyard to the battlefield." (CR 400.7, 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT_CARD_IN_YOUR_GRAVEYARD], effects::return_first_target_to_battlefield),
    rebound: true,
    ..oracle::PROFOUND_JOURNEY
};
