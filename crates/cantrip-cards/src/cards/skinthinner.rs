use cantrip_api::*;
use cantrip_mechanics::{effects, morph, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature is turned face up, destroy target nonblack creature. It can't be regenerated" (CR 708.8, 701.8a, 701.19).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{3}{B}{B}")), "Morph {3}{B}{B}")],
    abilities: &[triggered(
        triggers::THIS_TURNED_FACE_UP,
        effects::destroy_first_target_no_regen,
        "When this creature is turned face up, destroy target nonblack creature. It can't be regenerated.",
    )
    .targets(&[targets::NONBLACK_CREATURE])],
    ..oracle::SKINTHINNER
};
