use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects};
use cantrip_oracle as oracle;

/// "This spell costs {1} less to cast for each creature you control with a +1/+1 counter on it." (CR 601.2f, 118.7a): counted as
/// the cost is determined; only generic mana is reduced.
fn this_costs_less(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(effects::creatures_you_control_with_plus_one_counters(q, player).len() as u32)
}

/// "Creature spells you cast cost {1} less to cast for each creature you control with a +1/+1 counter on it." (CR 601.2f, 118.7a).
fn creature_spells_cost_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let n = effects::creatures_you_control_with_plus_one_counters(q, q.controller(source)).len() as u32;
    cost_reduction::spells_you_cast(q, source, player, costed, CardType::Creature, n)
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[this_costs_less],
    cost_changes: &[creature_spells_cost_less],
    ..oracle::HAMZA_GUARDIAN_OF_ARASHIN
};
