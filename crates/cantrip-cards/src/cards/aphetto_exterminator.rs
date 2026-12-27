use cantrip_api::*;
use cantrip_mechanics::{effects, morph, targets, triggers::THIS_TURNED_FACE_UP};
use cantrip_oracle as oracle;

/// "When this creature is turned face up, target creature gets -3/-3 until end of turn" (CR 702.37e, 611.2a, 613.4c): the target is
/// chosen as the trigger goes on the stack and the -3/-3 is not applied if it is gone (CR 608.2b). Morph {3}{B} (CR 702.37a).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{3}{B}")), "Morph {3}{B}")],
    abilities: &[triggered(
        THIS_TURNED_FACE_UP,
        effects::target_creature_gets::<-3, -3>,
        "When this creature is turned face up, target creature gets -3/-3 until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::APHETTO_EXTERMINATOR
};
