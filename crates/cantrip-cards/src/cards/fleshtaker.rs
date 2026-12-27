use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_SACRIFICE_ANOTHER_CREATURE,
            effects::gain_life_and_scry::<1, 1>,
            "Whenever you sacrifice another creature, you gain 1 life and scry 1.",
        ),
        ability(
            cost("{1}").and(sacrifice(1, targets::filters::another_creature)),
            effects::pump_self::<2, 2>,
            "{1}, Sacrifice another creature: This creature gets +2/+2 until end of turn.",
        ),
    ],
    ..oracle::FLESHTAKER
};
