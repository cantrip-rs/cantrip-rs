use cantrip_api::*;
use cantrip_mechanics::{effects, targets, two_less_with_delirium};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLAND_PERMANENT], effects::destroy_first_target),
    own_cost_changes: &[two_less_with_delirium],
    ..oracle::DRAG_TO_THE_ROOTS
};
