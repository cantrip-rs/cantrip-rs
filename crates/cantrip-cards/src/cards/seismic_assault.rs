use cantrip_api::*;
use cantrip_mechanics::{effects, targets, targets::filters};
use cantrip_oracle as oracle;

/// "Discard a land card: This enchantment deals 2 damage to any target." (CR 602.1, 701.9a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
                discard(1, filters::land),
                effects::damage_first_target::<2>,
                "Discard a land card: This enchantment deals 2 damage to any target.",
            )
            .targets(&[targets::ANY]),
    ],
    ..oracle::SEISMIC_ASSAULT
};
