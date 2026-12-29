use cantrip_api::*;
use cantrip_mechanics::{affinity, effects, targets};
use cantrip_oracle as oracle;

/// "Return target artifact to its owner's hand" (CR 608.2b, 400.3).
pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_artifacts],
    spell: spell(&[targets::ARTIFACT], effects::return_first_target_to_hand),
    ..oracle::INTO_THIN_AIR
};
