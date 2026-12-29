use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature with power 4 or greater. You gain 3 life." (CR 701.8a, 119.3, 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_WITH_POWER_4_OR_GREATER], effects::destroy_first_target_and_gain_life::<3>),
    ..oracle::TRIUMPHANT_SURGE
};
