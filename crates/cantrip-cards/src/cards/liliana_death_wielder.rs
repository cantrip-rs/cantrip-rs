use cantrip_api::*;
use cantrip_mechanics::{effects, graveyards, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(2),
            effects::put_counters_on_target::<{ CounterKind::MinusOne as usize }, 1>,
            "+2: Put a -1/-1 counter on up to one target creature.",
        )
        .targets(&[targets::CREATURE.optional()]),
        ability(loyalty(-3), effects::destroy_first_target, "\u{2212}3: Destroy target creature with a -1/-1 counter on it.")
            .targets(&[targets::CREATURE_WITH_A_MINUS_ONE_COUNTER]),
        ability(
            loyalty(-10),
            graveyards::return_all_creature_cards_from_your_graveyard,
            "\u{2212}10: Return all creature cards from your graveyard to the battlefield.",
        ),
    ],
    ..oracle::LILIANA_DEATH_WIELDER
};
