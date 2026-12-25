use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature with a counter on it" (CR 115.1, 122.1): a creature on the battlefield with at least one counter of any kind.
fn creature_with_a_counter(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if q.obj(id).has_counters())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{U}").and(TAP),
        effects::return_first_target_to_hand,
        "{1}{U}, {T}: Return target creature with a counter on it to its owner's hand.",
    )
    .targets(&[target(creature_with_a_counter)])],
    ..oracle::RAZORFIN_ABOLISHER
};
