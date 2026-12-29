use cantrip_api::*;
use cantrip_mechanics::{effects, morph, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature is turned face up, target creature gets +3/+3 until end of turn" (CR 708.8, 611.2a).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{2}{G}")), "Morph {2}{G}")],
    abilities: &[triggered(
        triggers::THIS_TURNED_FACE_UP,
        effects::target_creature_gets::<3, 3>,
        "When this creature is turned face up, target creature gets +3/+3 until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::PATRON_OF_THE_WILD
};
