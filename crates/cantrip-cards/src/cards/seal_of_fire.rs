use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Sacrifice this enchantment: It deals 2 damage to any target." (CR 602.1, 701.21a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
                SACRIFICE_THIS,
                effects::damage_first_target::<2>,
                "Sacrifice this enchantment: It deals 2 damage to any target.",
            )
            .targets(&[targets::ANY]),
    ],
    ..oracle::SEAL_OF_FIRE
};
