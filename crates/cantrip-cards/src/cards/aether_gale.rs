use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return six target nonland permanents to their owners' hands." (CR 601.2c, 115.3): six different targets, and those still
/// legal as it resolves go to their owners' hands together (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLAND_PERMANENT.between(6, 6)], effects::return_each_target_to_hand),
    ..oracle::AETHER_GALE
};
