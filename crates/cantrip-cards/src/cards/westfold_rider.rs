use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Sacrifice this creature: Destroy target artifact or enchantment. Activate only as a sorcery." (CR 602.5b, 701.8a): the
/// ability is activated only at sorcery speed; the target is chosen when it is activated.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        SACRIFICE_THIS,
        effects::destroy_first_target,
        "Sacrifice this creature: Destroy target artifact or enchantment. Activate only as a sorcery.",
    )
    .sorcery_speed()
    .targets(&[targets::ARTIFACT_OR_ENCHANTMENT])],
    ..oracle::WESTFOLD_RIDER
};
