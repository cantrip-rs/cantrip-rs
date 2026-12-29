use cantrip_api::*;
use cantrip_mechanics::{effects, morph, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature is turned face up, destroy target land" (CR 708.8, 701.8a).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{4}{R}")), "Morph {4}{R}")],
    abilities: &[triggered(
        triggers::THIS_TURNED_FACE_UP,
        effects::destroy_first_target,
        "When this creature is turned face up, destroy target land.",
    )
    .targets(&[targets::LAND])],
    ..oracle::SHALESKIN_PLOWER
};
