use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{1}, Pay 2 life: This enchantment deals 1 damage to any target." (CR 119.4, 120.3).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
                cost("{1}").and(life(2)),
                effects::damage_first_target::<1>,
                "{1}, Pay 2 life: This enchantment deals 1 damage to any target.",
            )
            .targets(&[targets::ANY]),
    ],
    ..oracle::RECKLESS_ASSAULT
};
