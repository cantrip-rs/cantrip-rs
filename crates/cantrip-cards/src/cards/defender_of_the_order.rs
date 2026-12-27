use cantrip_api::*;
use cantrip_mechanics::{effects, morph, triggers::THIS_TURNED_FACE_UP};
use cantrip_oracle as oracle;

/// "When this creature is turned face up, creatures you control get +0/+2 until end of turn" (CR 702.37e, 611.2c): the creatures you
/// control as the trigger resolves, this one among them, and none that comes later. Morph {W}{W} (CR 702.37a).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{W}{W}")), "Morph {W}{W}")],
    abilities: &[triggered(
        THIS_TURNED_FACE_UP,
        effects::creatures_you_control_get::<0, 2>,
        "When this creature is turned face up, creatures you control get +0/+2 until end of turn.",
    )],
    ..oracle::DEFENDER_OF_THE_ORDER
};
