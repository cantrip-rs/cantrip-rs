use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), effects::gain_life_per_creature_you_control::<1>, "+2: You gain 1 life for each creature you control."),
        ability(loyalty(-3), effects::creatures_you_control_get::<2, 2>, "\u{2212}3: Creatures you control get +2/+2 until end of turn."),
        ability(
            loyalty(-9),
            effects::your_life_total_in_plus_one_counters_on_target,
            "\u{2212}9: Put X +1/+1 counters on target creature, where X is your life total.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::AJANI_WISE_COUNSELOR
};
