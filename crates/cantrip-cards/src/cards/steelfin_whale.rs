use cantrip_api::*;
use cantrip_mechanics::triggers::ARTIFACT_YOU_CONTROL_ENTERS;
use cantrip_mechanics::{affinity, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_artifacts],
    abilities: &[triggered(ARTIFACT_YOU_CONTROL_ENTERS, effects::untap_self, "Whenever an artifact you control enters, untap this creature.")],
    ..oracle::STEELFIN_WHALE
};
