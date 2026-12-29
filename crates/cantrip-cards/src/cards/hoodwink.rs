use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target artifact, enchantment, or land to its owner's hand." (CR 400.3, 115.1): the target is any one of those types on the
/// battlefield, and a spell whose only target has become illegal does nothing (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_ENCHANTMENT_OR_LAND], effects::return_first_target_to_hand),
    ..oracle::HOODWINK
};
