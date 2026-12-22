use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Constellation — Whenever this creature or another enchantment you control enters, you gain 1 life." (CR 603.6a, 700.7)
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::ENCHANTMENT }>),
            effects::gain_life_amount::<1>,
            "Constellation — Whenever this creature or another enchantment you control enters, you gain 1 life.",
        ),
        // "{W}{B}, Pay 1 life: Each opponent loses 1 life." (CR 118.3, 119.4)
        ability(cost("{W}{B}").and(Cost::pay_life(1)), effects::each_opponent_loses_1_life, "{W}{B}, Pay 1 life: Each opponent loses 1 life."),
    ],
    ..oracle::UNDERWORLD_COINSMITH
};
