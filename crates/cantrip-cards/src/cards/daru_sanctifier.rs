use cantrip_api::*;
use cantrip_mechanics::{effects, morph, targets, triggers::THIS_TURNED_FACE_UP};
use cantrip_oracle as oracle;

/// "When this creature is turned face up, destroy target enchantment" (CR 702.37e, 701.8a): the target is chosen as the trigger goes
/// on the stack, and nothing happens if none is there or it is gone (CR 608.2b). Morph {1}{W} (CR 702.37a).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{1}{W}")), "Morph {1}{W}")],
    abilities: &[triggered(THIS_TURNED_FACE_UP, effects::destroy_first_target, "When this creature is turned face up, destroy target enchantment.")
        .targets(&[targets::ENCHANTMENT])],
    ..oracle::DARU_SANCTIFIER
};
