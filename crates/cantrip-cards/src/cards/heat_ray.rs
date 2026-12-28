use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Heat Ray deals X damage to target creature." (CR 107.3a, 120.3): X is the value announced as it was cast; the creature is the
/// one target, and the spell does nothing if it is illegal as the spell resolves (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::damage_first_target_x),
    ..oracle::HEAT_RAY
};
