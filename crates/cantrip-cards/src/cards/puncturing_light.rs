use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target attacking or blocking creature with power 3 or less" (CR 115.1, 508.1k, 509.1g, 208.1): judged as it is chosen and again as
/// the spell resolves (CR 608.2b).
fn attacking_or_blocking_creature_with_power_3_or_less(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::attacking_or_blocking_creature_filter(q, asker, t) && targets::creature_with_power_at_most::<3>(q, asker, t)
}

/// "Destroy target attacking or blocking creature with power 3 or less." (CR 701.8a, 608.2b)
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(attacking_or_blocking_creature_with_power_3_or_less)], effects::destroy_first_target),
    ..oracle::PUNCTURING_LIGHT
};
