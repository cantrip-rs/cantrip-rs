use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "This spell costs {2} less to cast if it targets a permanent with mana value 1" (CR 601.2c, 601.2f, 202.3): judged once the
/// target is announced, as the total cost is determined, by the mana value the target has then; generic mana only (CR 118.7a).
fn less_for_a_mana_value_one_target(q: &dyn Query, _: ObjectId, _: PlayerId, _: Costed, targets: &[Target]) -> CostDelta {
    let one = targets.iter().filter_map(|t| t.object()).any(|permanent| q.mana_value(permanent) == 1);
    if one { CostDelta::less(2) } else { CostDelta::NONE }
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_OR_VEHICLE_AN_OPPONENT_CONTROLS], effects::return_first_target_to_hand_then_draw_a_card),
    own_cost_changes: &[less_for_a_mana_value_one_target],
    ..oracle::ROADSIDE_BLOWOUT
};
