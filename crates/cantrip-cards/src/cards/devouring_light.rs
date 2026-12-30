use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Exile target attacking or blocking creature." (CR 701.13a, 115.1). Convoke is the `convoke` field (CR 702.51).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ATTACKING_OR_BLOCKING_CREATURE], effects::exile_first_target),
    ..oracle::DEVOURING_LIGHT
};
