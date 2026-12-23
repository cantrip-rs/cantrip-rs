use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{2}{W}").and(TAP).and(SACRIFICE_THIS),
            effects::destroy_first_target,
            "{2}{W}, {T}, Sacrifice this artifact: Destroy target artifact or enchantment.",
        )
        .targets(&[targets::ARTIFACT_OR_ENCHANTMENT]),
    ],
    ..oracle::DISPELLERS_CAPSULE
};
