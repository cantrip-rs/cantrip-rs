use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Destroy target artifact or enchantment."
pub static CARD: CardDef = CardDef {
    abilities: &[triggers::CASCADE],
    spell: spell(&[targets::ARTIFACT_OR_ENCHANTMENT], effects::destroy_first_target),
    ..oracle::NATURAL_RECLAMATION
};
