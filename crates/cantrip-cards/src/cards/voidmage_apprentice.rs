use cantrip_api::*;
use cantrip_mechanics::{effects, morph, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature is turned face up, counter target spell" (CR 708.8, 701.6a).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{2}{U}{U}")), "Morph {2}{U}{U}")],
    abilities: &[triggered(
        triggers::THIS_TURNED_FACE_UP,
        effects::counter_first_target,
        "When this creature is turned face up, counter target spell.",
    )
    .targets(&[targets::SPELL])],
    ..oracle::VOIDMAGE_APPRENTICE
};
