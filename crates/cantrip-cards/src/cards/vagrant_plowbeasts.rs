use cantrip_api::*;
use cantrip_mechanics::{regenerate, targets};
use cantrip_oracle as oracle;

/// "Target creature with power 5 or greater" (CR 115.1): a creature whose power is at least 5, as the game sees it now.
fn creature_with_power_five_or_greater(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).power.is_some_and(|v| v >= 5))
}

/// "{1}: Regenerate target creature with power 5 or greater." (CR 701.19a).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}"),
        regenerate::target_effect,
        "{1}: Regenerate target creature with power 5 or greater.",
    )
    .targets(&[target(creature_with_power_five_or_greater)])],
    ..oracle::VAGRANT_PLOWBEASTS
};
