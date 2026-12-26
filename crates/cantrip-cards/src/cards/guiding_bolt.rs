use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature with power 4 or greater. Scry 2." The power is read as the target is chosen and again as the spell
/// resolves (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_WITH_POWER_4_OR_GREATER], effects::destroy_first_target_then_scry::<2>),
    ..oracle::GUIDING_BOLT
};
