use cantrip_api::*;
use cantrip_mechanics::affinity;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_artifacts],
    cost_changes: &[affinity::artifact_creature_spells_you_cast_have_affinity_for_artifacts],
    ..oracle::MYCOSYNTH_GOLEM
};
