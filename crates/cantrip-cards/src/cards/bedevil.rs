use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target artifact, creature, or planeswalker." (CR 701.8)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_CREATURE_OR_PLANESWALKER], effects::destroy_first_target),
    ..oracle::BEDEVIL
};
