use cantrip_api::*;
use cantrip_mechanics::{affinity, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_artifacts],
    spell: spell(&[targets::SPELL], effects::counter_first_target_into_exile),
    ..oracle::ASSERT_AUTHORITY
};
