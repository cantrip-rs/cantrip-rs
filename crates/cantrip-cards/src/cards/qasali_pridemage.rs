use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::EXALTED,
        ability(cost("{1}").and(SACRIFICE_THIS), effects::destroy_first_target, "{1}, Sacrifice this creature: Destroy target artifact or enchantment.")
            .targets(&[targets::ARTIFACT_OR_ENCHANTMENT]),
    ],
    ..oracle::QASALI_PRIDEMAGE
};
