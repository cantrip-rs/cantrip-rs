use cantrip_api::*;
use cantrip_mechanics::{effects, morph, targets, triggers::THIS_TURNED_FACE_UP};
use cantrip_oracle as oracle;

/// "Return target creature to its owner's hand" (CR 400.3): the target is chosen when the trigger goes on the stack, and it
/// is returned only when the trigger resolves. Morph {2}{U} (CR 702.37a); the trigger fires only when turned face up.
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{2}{U}")), "Morph {2}{U}")],
    abilities: &[triggered(
        THIS_TURNED_FACE_UP,
        effects::return_first_target_to_hand,
        "When this creature is turned face up, return target creature to its owner's hand.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::ECHO_TRACER
};
