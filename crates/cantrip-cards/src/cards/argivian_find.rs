use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target artifact or enchantment card from your graveyard to your hand" (CR 115.1, 400.3): an instant; the target does
/// nothing if the card has left the graveyard by then (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_ENCHANTMENT_CARD_IN_YOUR_GRAVEYARD], effects::return_first_target_to_hand),
    ..oracle::ARGIVIAN_FIND
};
