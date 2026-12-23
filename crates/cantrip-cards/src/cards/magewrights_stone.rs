use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature that has an activated ability with {T} in its cost" (CR 115.1, 602.1): a creature on the battlefield with
/// an activated ability whose cost includes {T}, a mana ability included (CR 605.1a), as it is now.
fn creature_with_a_tap_activated_ability(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t)
        && matches!(t, Target::Object(id) if q.chars(id).abilities().any(|a| q.activated_ability(a).is_some_and(|d| d.cost.taps())))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}").and(TAP), effects::untap_targets, "{1}, {T}: Untap target creature that has an activated ability with {T} in its cost.")
        .targets(&[target(creature_with_a_tap_activated_ability)])],
    ..oracle::MAGEWRIGHTS_STONE
};
