use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{1}{R}, Sacrifice a creature: This enchantment deals 2 damage to any target." (CR 602.1, 701.21a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
                cost("{1}{R}").and(sacrifice(1, targets::filters::creature)),
                effects::damage_first_target::<2>,
                "{1}{R}, Sacrifice a creature: This enchantment deals 2 damage to any target.",
            )
            .targets(&[targets::ANY]),
    ],
    ..oracle::BLOOD_RITES
};
