use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

/// "Destroy target artifact or enchantment." (CR 701.8a, 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_ENCHANTMENT], effects::destroy_first_target),
    ways: &[flashback::way(cost("{4}{W}{W}"), "Flashback {4}{W}{W}")],
    ..oracle::RAY_OF_DISTORTION
};
