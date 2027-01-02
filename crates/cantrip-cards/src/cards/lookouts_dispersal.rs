use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, lands, targets};
use cantrip_oracle as oracle;

/// "This spell costs {1} less to cast if you control a Pirate." (CR 601.2f, 118.7a) "Counter target spell unless its
/// controller pays {4}." (CR 118.12a)
pub static CARD: CardDef = CardDef {
    own_cost_changes: &[cost_reduction::less_if_you_control_subtype::<1, { lands::sub(Subtype::Pirate) }>],
    spell: spell(&[targets::SPELL], effects::counter_first_target_unless_pays::<4>),
    ..oracle::LOOKOUTS_DISPERSAL
};
