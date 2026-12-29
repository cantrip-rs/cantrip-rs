use cantrip_api::*;
use cantrip_mechanics::{effects, morph, triggers};
use cantrip_oracle as oracle;

/// "When this creature is turned face up, untap it" (CR 708.8, 701.26b): untaps only this creature.
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{1}{W}")), "Morph {1}{W}")],
    abilities: &[triggered(
        triggers::THIS_TURNED_FACE_UP,
        effects::untap_self,
        "When this creature is turned face up, untap it.",
    )],
    ..oracle::LIEGE_OF_THE_AXE
};
