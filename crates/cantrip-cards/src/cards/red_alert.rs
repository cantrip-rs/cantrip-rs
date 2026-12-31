use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[cost_reduction::less_if_a_creature_attacks_you::<2>],
    spell: spell(&[], effects::creatures_you_control_get::<2, 0>),
    ..oracle::RED_ALERT
};
