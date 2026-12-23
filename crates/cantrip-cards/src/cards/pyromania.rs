use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{1}{R}, Discard a card at random: This enchantment deals 1 damage to any target." (CR 602.1, 701.9b).
/// "{1}{R}, Sacrifice this enchantment: It deals 1 damage to any target." (CR 602.1, 701.21a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
                cost("{1}{R}").and(discard_cards_at_random(1)),
                effects::damage_first_target::<1>,
                "{1}{R}, Discard a card at random: This enchantment deals 1 damage to any target.",
            )
            .targets(&[targets::ANY]),
        ability(
                cost("{1}{R}").and(SACRIFICE_THIS),
                effects::damage_first_target::<1>,
                "{1}{R}, Sacrifice this enchantment: It deals 1 damage to any target.",
            )
            .targets(&[targets::ANY]),
    ],
    ..oracle::PYROMANIA
};
