use cantrip_api::*;
use cantrip_mechanics::{artifacts_you_control, effects, targets};
use cantrip_oracle as oracle;

/// "Metalcraft — This spell costs {1} less to cast if you control three or more artifacts" (CR 207.2c, 601.2f): counted as the spell
/// is cast, from the artifacts its caster controls at that point; the reduction is generic only, so {U}{U} stays.
fn costs_1_less_with_metalcraft(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    if artifacts_you_control(q, player) >= 3 {
        CostDelta::less(1)
    } else {
        CostDelta::NONE
    }
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], effects::counter_first_target),
    own_cost_changes: &[costs_1_less_with_metalcraft],
    ..oracle::STOIC_REBUTTAL
};
