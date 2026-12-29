use cantrip_api::*;
use cantrip_mechanics::{effects, morph, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature is turned face up, it deals 2 damage to any target" (CR 708.8, 120.3).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{2}{R}")), "Morph {2}{R}")],
    abilities: &[triggered(
        triggers::THIS_TURNED_FACE_UP,
        effects::damage_first_target::<2>,
        "When this creature is turned face up, it deals 2 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::SKIRK_MARAUDER
};
