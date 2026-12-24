use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target exiled card with flashback you own to your hand." (CR 115.1, 400.7): the target is an exiled card that has
/// flashback and is owned by its caster, so an exiled card without flashback is no legal target and is refused.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::EXILED_CARD_WITH_FLASHBACK_YOU_OWN], effects::return_first_target_to_hand),
    ..oracle::RUNIC_REPETITION
};
