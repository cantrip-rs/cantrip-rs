use cantrip_api::*;
use cantrip_mechanics::history;
use cantrip_oracle as oracle;

/// "This spell costs {1} less to cast if you attacked this turn" (raid): judged as the total cost is determined (CR 601.2f).
fn less_if_you_attacked(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    if history::creatures_attacked_with(q, player) > 0 { CostDelta::less(1) } else { CostDelta::NONE }
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[less_if_you_attacked],
    ..oracle::SIREN_REAVER
};
