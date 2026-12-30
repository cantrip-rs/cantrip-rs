use cantrip_api::*;
use cantrip_mechanics::{affinity, effects};
use cantrip_oracle as oracle;

/// "Creatures you control get +2/+1 until end of turn." (CR 611.2a, 611.2c, 514.2).
pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_artifacts],
    spell: spell(&[], effects::creatures_you_control_get::<2, 1>),
    ..oracle::PLATED_ONSLAUGHT
};
