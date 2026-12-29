use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target artifact with mana value 3 or less" (CR 115.1, 202.3): an artifact on the battlefield whose mana value is 3 or less.
fn artifact_with_mana_value_three_or_less(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::ARTIFACT.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.mana_value(id) <= 3)
}

const ARTIFACT_WITH_MANA_VALUE_THREE_OR_LESS: TargetSpec = target(artifact_with_mana_value_three_or_less);

/// "Destroy target artifact with mana value 3 or less. You gain 3 life." (CR 701.8a, 119.3, 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[ARTIFACT_WITH_MANA_VALUE_THREE_OR_LESS], effects::destroy_first_target_and_gain_life::<3>),
    ..oracle::LUCKY_OFFERING
};
