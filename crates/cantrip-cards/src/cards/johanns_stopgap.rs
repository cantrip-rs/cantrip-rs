use cantrip_api::*;
use cantrip_mechanics::{bargain, cost_reduction, effects, targets};
use cantrip_oracle as oracle;

/// "Bargain. This spell costs {2} less to cast if it's bargained." (CR 702.166a, 601.2f): its mana value stays 4 (CR 202.3).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLAND_PERMANENT], effects::return_first_target_to_hand_then_draw_a_card),
    optional_cost: Some(bargain::OPTIONAL_COST),
    labels: bargain::LABELS,
    own_cost_changes: &[cost_reduction::less_if_optional_cost_paid::<2>],
    ..oracle::JOHANNS_STOPGAP
};
