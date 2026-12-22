use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target nonsnow creature" (CR 115.1, 205.4g), judged again as the spell resolves (CR 608.2b).
fn nonsnow_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE.filter)(q, asker, t) && matches!(t, Target::Object(id) if !q.chars(id).supertypes.snow)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(nonsnow_creature)], effects::destroy_first_target),
    ..oracle::CHILL_TO_THE_BONE
};
