use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target artifact card from your graveyard to the battlefield" (CR 115.1, 400.3): a sorcery; the target does nothing if the
/// card has left the graveyard by then (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_CARD_IN_YOUR_GRAVEYARD], effects::return_first_target_to_battlefield),
    ..oracle::ARGIVIAN_RESTORATION
};
