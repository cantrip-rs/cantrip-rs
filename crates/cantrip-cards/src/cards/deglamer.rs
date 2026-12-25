use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "Choose target artifact or enchantment. Its owner shuffles it into their library" (CR 701.24a): the shared effect
/// (`library::shuffle_first_target_in`). Unravel the Aether is the same call.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_ENCHANTMENT], library::shuffle_first_target_in),
    ..oracle::DEGLAMER
};
