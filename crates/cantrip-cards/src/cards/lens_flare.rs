use cantrip_api::*;
use cantrip_mechanics::{affinity, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_artifacts],
    spell: spell(&[targets::ATTACKING_OR_BLOCKING_CREATURE], effects::damage_first_target::<5>),
    ..oracle::LENS_FLARE
};
