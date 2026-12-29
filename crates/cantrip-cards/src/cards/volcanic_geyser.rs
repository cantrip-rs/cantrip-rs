use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Volcanic Geyser deals X damage to any target." (CR 107.3a, 120.3): X is the value announced as it was cast; the spell does
/// nothing if its one target is illegal as it resolves (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effects::damage_first_target_x),
    ..oracle::VOLCANIC_GEYSER
};
