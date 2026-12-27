use cantrip_api::*;
use cantrip_mechanics::{effects, morph, targets, triggers::THIS_TURNED_FACE_UP};
use cantrip_oracle as oracle;

/// "When this creature is turned face up, target creature you control gains protection from the color of your choice until end of
/// turn" (CR 702.37e, 702.16a, 608.2d): the colour is chosen as the trigger resolves (the same helper Mother of Runes uses).
/// Morph {3}{W} (CR 702.37a).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{3}{W}")), "Morph {3}{W}")],
    abilities: &[triggered(
        THIS_TURNED_FACE_UP,
        effects::target_creature_you_control_gains_protection_from_chosen_color,
        "When this creature is turned face up, target creature you control gains protection from the color of your choice until end of turn.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::AVEN_LIBERATOR
};
