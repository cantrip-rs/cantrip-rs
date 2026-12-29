use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature with power 2 or less." (CR 701.8a, 608.2b)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_WITH_POWER_2_OR_LESS], effects::destroy_first_target),
    ..oracle::DEFEAT
};
