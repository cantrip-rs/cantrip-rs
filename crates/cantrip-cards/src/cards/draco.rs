use cantrip_api::*;
use cantrip_mechanics::{domain, effects, triggers};
use cantrip_oracle as oracle;

/// "This spell costs {2} less to cast for each basic land type among lands you control" (CR 601.2f, 118.7a).
fn less_for_each_basic_land_type(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(2 * u32::from(domain::count(q, player)))
}

/// "At the beginning of your upkeep, sacrifice this creature unless you pay {10}. This cost is reduced by {2} for each basic land type
/// among lands you control." (CR 118.12a, 701.21a, 118.7a): the payment is counted as the ability resolves, for its controller, and cannot go
/// below {0}.
fn sacrifice_unless_pay_reduced(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let reduction = 2 * domain::count(g, item.controller) as u32;
    effects::sacrifice_this_unless_pay(g, item, Cost::mana(generic(10u32.saturating_sub(reduction))))
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[less_for_each_basic_land_type],
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        sacrifice_unless_pay_reduced,
        "Domain \u{2014} At the beginning of your upkeep, sacrifice this creature unless you pay {10}. This cost is reduced by {2} for each basic land type among lands you control.",
    )],
    ..oracle::DRACO
};
