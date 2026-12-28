use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target artifact or enchantment. You gain 4 life." (CR 701.8, 119.3): the life is gained as the second
/// instruction, not only when the target is destroyed. The whole spell fizzles if its target is illegal (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_ENCHANTMENT], effects::destroy_first_target_and_gain_life::<4>),
    ..oracle::INVOKE_THE_DIVINE
};
