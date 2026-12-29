use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target permanent with mana value 1": a permanent whose mana value is exactly 1 (CR 202.3). An {X} on the battlefield counts as 0
/// (CR 202.3e), so an X-cost permanent does not qualify.
fn permanent_with_mana_value_1(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && q.mana_value(id) == 1)
}

/// Exile target permanent with mana value 1. (CR 701.13a, 608.2b)
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(permanent_with_mana_value_1)], effects::exile_first_target),
    ..oracle::ISOLATE
};
