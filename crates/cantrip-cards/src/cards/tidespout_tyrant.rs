use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a spell, return target permanent to its owner's hand." (CR 603.2, 115.1): the target is chosen as the
/// trigger goes on the stack, and the permanent may be any one, its controller's own included. Casting the
/// Tyrant itself triggers nothing: the ability functions only on the battlefield (CR 113.6).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOU_CAST_A_SPELL, effects::return_first_target_to_hand, "Whenever you cast a spell, return target permanent to its owner's hand.")
            .targets(&[targets::PERMANENT]),
    ],
    ..oracle::TIDESPOUT_TYRANT
};
