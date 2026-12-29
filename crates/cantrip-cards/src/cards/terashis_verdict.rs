use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target attacking creature with power 3 or less." (CR 701.8, 115.1, 508.1): the creature must be attacking and have power
/// 3 or less, checked as the spell is cast and again as it resolves (CR 608.2b).
fn attacking_creature_with_power_3_or_less(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::ATTACKING_CREATURE.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).power.is_some_and(|power| power <= 3))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(attacking_creature_with_power_3_or_less)], effects::destroy_first_target),
    ..oracle::TERASHIS_VERDICT
};
