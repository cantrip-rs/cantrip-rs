use cantrip_api::*;
use cantrip_mechanics::{effects, night, targets};
use cantrip_oracle as oracle;

/// "This spell costs {2} less to cast if it's night" (CR 601.2f, 118.7a): read as the total cost is determined, so the shared
/// `night::it_is_night` decides it (CR 732.1). Generic mana only.
fn less_if_it_is_night(q: &dyn Query, _: ObjectId, _: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    if night::it_is_night(q) {
        CostDelta::less(2)
    } else {
        CostDelta::NONE
    }
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effects::damage_first_target::<3>),
    own_cost_changes: &[less_if_it_is_night],
    ..oracle::MOONRAGERS_SLASH
};
