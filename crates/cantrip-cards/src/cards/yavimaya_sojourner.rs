use cantrip_api::*;
use cantrip_mechanics::domain;
use cantrip_oracle as oracle;

/// "This spell costs {1} less to cast for each basic land type among lands you control" (CR 601.2f, 118.7a).
fn less_for_each_basic_land_type(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(u32::from(domain::count(q, player)))
}

pub static CARD: CardDef = CardDef { own_cost_changes: &[less_for_each_basic_land_type], ..oracle::YAVIMAYA_SOJOURNER };
