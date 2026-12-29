use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, lands, targets};
use cantrip_oracle as oracle;

/// "This spell costs {1} less to cast if you control a Wizard. Counter target spell." (CR 601.2f, 118.7a, 701.6a): the cost is
/// judged once, as the total cost is determined.
pub static CARD: CardDef = CardDef {
    own_cost_changes: &[cost_reduction::less_if_you_control_subtype::<1, { lands::sub(Subtype::Wizard) }>],
    spell: spell(&[targets::SPELL], effects::counter_first_target),
    ..oracle::WIZARDS_RETORT
};
