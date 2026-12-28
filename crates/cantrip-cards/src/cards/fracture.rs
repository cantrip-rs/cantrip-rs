use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Target artifact, enchantment, or planeswalker (CR 115.1): a permanent that is an artifact, an enchantment, or a planeswalker.
fn artifact_enchantment_or_planeswalker(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::ARTIFACT_OR_ENCHANTMENT.filter)(q, asker, t) || (targets::PLANESWALKER.filter)(q, asker, t)
}

/// "Destroy target artifact, enchantment, or planeswalker." (CR 115.1, 701.8).
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(artifact_enchantment_or_planeswalker)], effects::destroy_first_target),
    ..oracle::FRACTURE
};
