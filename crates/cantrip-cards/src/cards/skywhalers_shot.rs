use cantrip_api::*;
use cantrip_mechanics::{effects, targets::filters};
use cantrip_oracle as oracle;

/// "Target creature with power 3 or greater" (CR 115.1, 208.1): its power as the layers make it, judged as the spell is cast and
/// again as it resolves (CR 608.2b), so a creature that has shrunk below 3 is no longer a legal target.
fn creature_with_power_3_or_greater(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Object(id) = t else { return false };
    filters::creature(q, asker, id) && q.chars(id).power.is_some_and(|p| p >= 3)
}

const CREATURE_WITH_POWER_3_OR_GREATER: TargetSpec = target(creature_with_power_3_or_greater);

pub static CARD: CardDef = CardDef {
    spell: spell(&[CREATURE_WITH_POWER_3_OR_GREATER], effects::destroy_first_target_then_scry::<1>),
    ..oracle::SKYWHALERS_SHOT
};
