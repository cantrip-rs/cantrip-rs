use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "This spell costs {2} less to cast if you gained life this turn." (CR 601.2f, 118.7a): judged for the player casting it as the
/// total cost is determined; only generic mana is reduced, and the mana value stays 4 (the ruling).
fn less_after_gaining_life(q: &dyn Query, _: ObjectId, caster: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    if q.history().life_gained(caster) > 0 { CostDelta::less(2) } else { CostDelta::NONE }
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLAND_PERMANENT], effects::destroy_first_target),
    own_cost_changes: &[less_after_gaining_life],
    ..oracle::MORTALITY_SPEAR
};
