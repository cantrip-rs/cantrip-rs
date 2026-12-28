use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature that's one or more colors" (CR 115.1, 105.2): a creature that is a `targets::colored_permanent`, judged as it is
/// chosen and again as the spell resolves (CR 608.2b).
fn colored_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE.filter)(q, asker, t) && targets::colored_permanent(q, asker, t)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(colored_creature)], effects::destroy_first_target),
    ..oracle::REACH_OF_SHADOWS
};
