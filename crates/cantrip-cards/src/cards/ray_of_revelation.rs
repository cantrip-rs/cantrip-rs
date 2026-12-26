use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

/// "Destroy target enchantment." (CR 701.8a, 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ENCHANTMENT], effects::destroy_first_target),
    ways: &[flashback::way(cost("{G}"), "Flashback {G}")],
    ..oracle::RAY_OF_REVELATION
};
