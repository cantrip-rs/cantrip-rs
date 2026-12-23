use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature with power 4 or greater." (CR 701.8a.)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_WITH_POWER_4_OR_GREATER], effects::destroy_first_target),
    ..oracle::SMITE_THE_MONSTROUS
};
