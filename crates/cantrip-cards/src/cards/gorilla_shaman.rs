use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{X}{X}{1}: Destroy target noncreature artifact with mana value X." (CR 107.3, 601.2b-c, 202.3): X is announced as the ability is
/// activated and the target is chosen after it; it must be a noncreature artifact with mana value X, checked again on resolution.
fn noncreature_artifact_with_mana_value_x(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::NONCREATURE_ARTIFACT.filter)(q, asker, t) && matches!(t, Target::Object(id) if targets::mana_value_is_x(q, id))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{X}{X}{1}"), effects::destroy_first_target, "{X}{X}{1}: Destroy target noncreature artifact with mana value X.")
        .targets(&[target(noncreature_artifact_with_mana_value_x)])
        .targets_after_x()],
    ..oracle::GORILLA_SHAMAN
};
