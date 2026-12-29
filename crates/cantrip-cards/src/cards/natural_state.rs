use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target artifact or enchantment with mana value 3 or less." (CR 115.1, 202.3): the mana value is checked as the spell is
/// cast and again as it resolves (CR 608.2b).
fn artifact_or_enchantment_mv3(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::ARTIFACT_OR_ENCHANTMENT.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.mana_value(id) <= 3)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(artifact_or_enchantment_mv3)], effects::destroy_first_target),
    ..oracle::NATURAL_STATE
};
