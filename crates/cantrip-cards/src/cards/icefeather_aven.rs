use cantrip_api::*;
use cantrip_mechanics::{effects, morph, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature is turned face up, you may return another target creature to its owner's hand" (CR 708.8).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{1}{G}{U}")), "Morph {1}{G}{U}")],
    abilities: &[triggered(
        triggers::THIS_TURNED_FACE_UP,
        effects::may_return_first_target_to_hand,
        "When this creature is turned face up, you may return another target creature to its owner's hand.",
    )
    .targets(&[targets::OTHER_CREATURE])],
    ..oracle::ICEFEATHER_AVEN
};
