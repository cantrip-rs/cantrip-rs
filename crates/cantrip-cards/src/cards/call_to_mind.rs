use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target instant or sorcery card from your graveyard to your hand" (CR 115.1, 400.3): a sorcery; the target does nothing if
/// the card has left the graveyard by then (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::INSTANT_OR_SORCERY_IN_YOUR_GRAVEYARD], effects::return_first_target_to_hand),
    ..oracle::CALL_TO_MIND
};
