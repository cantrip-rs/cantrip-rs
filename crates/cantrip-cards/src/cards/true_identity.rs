use cantrip_api::*;
use cantrip_mechanics::{disguise, effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[disguise::way(Cost::mana(mana("{W}")), "Disguise {W}")],
    // "This enchantment or another permanent you control" is any permanent you control.
    abilities: &[triggered(
        when_asked(EventMask::TURNED_FACE_UP, triggers::permanent_you_control_turned_face_up),
        effects::scry_then_draw::<1>,
        "Whenever this enchantment or another permanent you control is turned face up, scry 1, then draw a card. This ability triggers only once each turn.",
    )
    .triggers_each_turn(1)],
    ..oracle::TRUE_IDENTITY
};
