use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature and target land." (CR 115.1, 701.8): both targets are destroyed together, and either may be illegal.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE, targets::LAND], effects::destroy_each_target),
    ..oracle::SPITEFUL_BLOW
};
