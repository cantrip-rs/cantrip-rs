use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{3}{R}, Sacrifice this enchantment: It deals 5 damage to target player or planeswalker." (CR 602.1, 701.21a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
                cost("{3}{R}").and(SACRIFICE_THIS),
                effects::damage_first_target::<5>,
                "{3}{R}, Sacrifice this enchantment: It deals 5 damage to target player or planeswalker.",
            )
            .targets(&[targets::PLAYER_OR_PLANESWALKER]),
    ],
    ..oracle::FONT_OF_IRE
};
