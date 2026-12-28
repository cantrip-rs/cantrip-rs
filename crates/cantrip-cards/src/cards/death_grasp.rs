use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Death Grasp deals X damage to any target. You gain X life" (CR 120.3, 119.3): X is the value announced as it was cast (CR 107.3a).
/// The life does not depend on the damage dealt. With its one target illegal the spell doesn't resolve (CR 608.2b): no life either.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], |g, item| effects::damage_target_and_gain_life(g, item, item.x, item.x as i32)),
    ..oracle::DEATH_GRASP
};
