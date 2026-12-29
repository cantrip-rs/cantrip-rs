use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target artifact or creature with mana value X" (CR 115.1, 107.3a, 202.3): a permanent that is an artifact or a creature, with the
/// mana value the X announced (`targets::mana_value_is_x`), judged again as the ability resolves.
fn artifact_or_creature_with_mana_value_x(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id)
        && (q.chars(id).is(CardType::Artifact) || q.chars(id).is(CardType::Creature))
        && targets::mana_value_is_x(q, id))
}

/// "{X}{X}{1}: Destroy target artifact or creature with mana value X." (CR 602.2b, 107.3a): X is announced
/// first, then the target (CR 601.2b-c).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{X}{X}{1}"), effects::destroy_first_target, "{X}{X}{1}: Destroy target artifact or creature with mana value X.")
        .targets(&[target(artifact_or_creature_with_mana_value_x)])
        .targets_after_x()],
    ..oracle::DEEPFIRE_ELEMENTAL
};
