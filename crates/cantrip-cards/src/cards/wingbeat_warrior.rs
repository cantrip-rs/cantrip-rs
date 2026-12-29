use cantrip_api::*;
use cantrip_mechanics::{effects, morph, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature is turned face up, target creature gains first strike until end of turn" (CR 708.8,
/// 702.7, 611.2a).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{2}{W}")), "Morph {2}{W}")],
    abilities: &[triggered(
        triggers::THIS_TURNED_FACE_UP,
        effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::FirstStrike]).0 }>,
        "When this creature is turned face up, target creature gains first strike until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::WINGBEAT_WARRIOR
};
