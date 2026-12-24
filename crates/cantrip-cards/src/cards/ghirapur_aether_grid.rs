use cantrip_api::*;
use cantrip_mechanics::{effects, targets, untapped_artifact_you_control};
use cantrip_oracle as oracle;

/// "Tap two untapped artifacts you control: This enchantment deals 1 damage to any target." (CR 602.1, 118.3, 701.26a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
                tap_untapped(2, untapped_artifact_you_control),
                effects::damage_first_target::<1>,
                "Tap two untapped artifacts you control: This enchantment deals 1 damage to any target.",
            )
            .targets(&[targets::ANY]),
    ],
    ..oracle::GHIRAPUR_AETHER_GRID
};
