use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target blocked creature" (CR 115.1, 509.1h): a creature on the battlefield that has been blocked this combat, whether or not
/// its blockers are still there (CR 509.1h).
fn blocked_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if q.is_blocked(id))
}

/// "Destroy target blocked creature." (CR 701.8a, 608.2b)
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(blocked_creature)], effects::destroy_first_target),
    ..oracle::SMITE
};
