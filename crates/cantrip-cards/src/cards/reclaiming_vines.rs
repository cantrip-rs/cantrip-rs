use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target artifact, enchantment, or land." (CR 115.1, 701.8).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_ENCHANTMENT_OR_LAND], effects::destroy_first_target),
    ..oracle::RECLAIMING_VINES
};
