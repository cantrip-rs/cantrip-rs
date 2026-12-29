use cantrip_api::*;
use cantrip_mechanics::{effects, megamorph, targets, triggers::THIS_TURNED_FACE_UP};
use cantrip_oracle as oracle;

/// "When this creature is turned face up, counter target instant or sorcery spell." (CR 702.37e, 701.6a): the target is chosen as
/// the trigger goes on the stack, and with no such spell there the ability is removed (CR 603.3d). Flying is a core keyword;
/// megamorph {1}{U} (CR 702.37b).
pub static CARD: CardDef = CardDef {
    ways: &[megamorph::way(Cost::mana(mana("{1}{U}")), "Megamorph {1}{U}")],
    abilities: &[triggered(
        THIS_TURNED_FACE_UP,
        effects::counter_first_target,
        "When this creature is turned face up, counter target instant or sorcery spell.",
    )
    .targets(&[targets::INSTANT_OR_SORCERY_SPELL])],
    ..oracle::STRATUS_DANCER
};
