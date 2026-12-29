use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, lands, targets};
use cantrip_oracle as oracle;

/// "This spell costs {2} less to cast if you control a Wizard." (CR 601.2f, 118.7a) then "Wizard's Lightning deals 3 damage
/// to any target." (CR 115.4, 120.1).
pub static CARD: CardDef = CardDef {
    own_cost_changes: &[cost_reduction::less_if_you_control_subtype::<2, { lands::sub(Subtype::Wizard) }>],
    spell: spell(&[targets::ANY], effects::damage_first_target::<3>),
    ..oracle::WIZARDS_LIGHTNING
};
