use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When you cast a spell, return this creature to its owner's hand." (CR 603.2, 601.2i): any spell its controller casts.
/// The trigger goes on the stack above that spell, so the Herd is back in hand before the spell resolves. It returns only from
/// the battlefield (CR 400.7).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOU_CAST_A_SPELL, effects::return_this_to_hand, "When you cast a spell, return this creature to its owner's hand."),
    ],
    ..oracle::JACKALOPE_HERD
};
