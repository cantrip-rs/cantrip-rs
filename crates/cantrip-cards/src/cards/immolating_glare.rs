use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target attacking creature." (CR 506.4, 701.8a, 608.2b)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ATTACKING_CREATURE], effects::destroy_first_target),
    ..oracle::IMMOLATING_GLARE
};
