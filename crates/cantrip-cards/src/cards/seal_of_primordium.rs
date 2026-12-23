use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Sacrifice this enchantment: Destroy target artifact or enchantment." (CR 602.2, 701.8, 701.21a): the sacrifice is the whole
/// cost, paid as the ability is activated; the destroy needs an artifact or enchantment target. Ronom Unicorn and Keening
/// Apparition print the same sacrifice-then-destroy shape. Seal of Cleansing prints the same line.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        SACRIFICE_THIS,
        effects::destroy_first_target,
        "Sacrifice this enchantment: Destroy target artifact or enchantment.",
    )
    .targets(&[targets::ARTIFACT_OR_ENCHANTMENT])],
    ..oracle::SEAL_OF_PRIMORDIUM
};
