use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{1}, Sacrifice an artifact or creature: This enchantment deals 1 damage to any target." (CR 602.1, 701.21a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
                cost("{1}").and(sacrifice(1, targets::filters::artifact_or_creature)),
                effects::damage_first_target::<1>,
                "{1}, Sacrifice an artifact or creature: This enchantment deals 1 damage to any target.",
            )
            .targets(&[targets::ANY]),
    ],
    ..oracle::MAKESHIFT_MUNITIONS
};
