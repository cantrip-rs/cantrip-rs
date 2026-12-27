use cantrip_api::*;
use cantrip_mechanics::{effects, megamorph, targets, triggers::THIS_TURNED_FACE_UP};
use cantrip_oracle as oracle;

/// "When this creature is turned face up, destroy target artifact or enchantment an opponent controls" (CR 702.37e, 701.8a): the
/// target is chosen as the trigger goes on the stack and nothing happens if it is gone (CR 608.2b). Megamorph {1}{G} (CR 702.37b).
pub static CARD: CardDef = CardDef {
    ways: &[megamorph::way(Cost::mana(mana("{1}{G}")), "Megamorph {1}{G}")],
    abilities: &[triggered(
        THIS_TURNED_FACE_UP,
        effects::destroy_first_target,
        "When this creature is turned face up, destroy target artifact or enchantment an opponent controls.",
    )
    .targets(&[targets::ARTIFACT_OR_ENCHANTMENT_AN_OPPONENT_CONTROLS])],
    ..oracle::AINOK_SURVIVALIST
};
