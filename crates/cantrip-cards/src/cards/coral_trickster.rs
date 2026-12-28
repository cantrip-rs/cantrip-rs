use cantrip_api::*;
use cantrip_mechanics::{choose, morph, targets, triggers::THIS_TURNED_FACE_UP};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: choose::TAP_OR_UNTAP,
    ways: &[morph::way(Cost::mana(mana("{U}")), "Morph {U}")],
    abilities: &[triggered(THIS_TURNED_FACE_UP, choose::may_tap_or_untap_its_target, "When this creature is turned face up, you may tap or untap target permanent.")
        .targets(&[targets::PERMANENT])],
    ..oracle::CORAL_TRICKSTER
};
