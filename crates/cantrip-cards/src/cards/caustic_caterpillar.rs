use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{1}{G}, Sacrifice this creature: Destroy target artifact or enchantment." (CR 602.2, 701.8a, 118.3): the sacrifice is a cost.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{G}").and(SACRIFICE_THIS),
        effects::destroy_first_target,
        "{1}{G}, Sacrifice this creature: Destroy target artifact or enchantment.",
    )
    .targets(&[targets::ARTIFACT_OR_ENCHANTMENT])],
    ..oracle::CAUSTIC_CATERPILLAR
};
