use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{2}{R}{G}, Discard two cards at random: This enchantment deals 4 damage to any target." (CR 602.1, 701.9b).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
                cost("{2}{R}{G}").and(discard_cards_at_random(2)),
                effects::damage_first_target::<4>,
                "{2}{R}{G}, Discard two cards at random: This enchantment deals 4 damage to any target.",
            )
            .targets(&[targets::ANY]),
    ],
    ..oracle::METEOR_STORM
};
