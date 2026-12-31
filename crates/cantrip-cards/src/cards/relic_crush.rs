use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Up to one other target artifact or enchantment" (CR 115.3, 601.2c): any artifact or enchantment but the first target.
fn other_artifact_or_enchantment(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::ARTIFACT_OR_ENCHANTMENT.filter)(q, asker, t) && !q.chosen_targets().contains(&t)
}

/// "Destroy target artifact or enchantment and up to one other target artifact or enchantment." (CR 115.1, 701.8a). Both targets are
/// chosen as the spell is cast; those that are still legal targets when this resolves are destroyed.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_ENCHANTMENT, up_to_one(other_artifact_or_enchantment)], effects::destroy_each_target),
    ..oracle::RELIC_CRUSH
};
