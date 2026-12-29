use cantrip_api::*;
use cantrip_mechanics::{effects, morph, triggers};
use cantrip_oracle as oracle;

/// "When this creature is turned face up, creatures you control get +2/+2 until end of turn" (CR 708.8, 611.2c): no target.
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{3}{W}{W}")), "Morph {3}{W}{W}")],
    abilities: &[triggered(
        triggers::THIS_TURNED_FACE_UP,
        effects::creatures_you_control_get::<2, 2>,
        "When this creature is turned face up, creatures you control get +2/+2 until end of turn.",
    )],
    ..oracle::MASTER_OF_PEARLS
};
