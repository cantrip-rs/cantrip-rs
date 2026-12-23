use cantrip_api::*;
use cantrip_mechanics::{may_exile_target_until_leaves_effect, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Target creature with toughness 3 or greater" (CR 115.1): a creature on the battlefield, whoever controls it, whose toughness
/// the layers give now (so a counter or an effect moves it in and out of range).
fn creature_with_toughness_3_or_greater_filter(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).toughness.is_some_and(|v| v >= 3))
}

const CREATURE_WITH_TOUGHNESS_3_OR_GREATER: TargetSpec = target(creature_with_toughness_3_or_greater_filter);

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        may_exile_target_until_leaves_effect,
        "When this enchantment enters, you may exile target creature with toughness 3 or greater until this enchantment leaves the battlefield.",
    )
    .targets(&[CREATURE_WITH_TOUGHNESS_3_OR_GREATER])],
    ..oracle::SUSPENSION_FIELD
};
