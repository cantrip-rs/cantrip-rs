use cantrip_api::*;
use cantrip_mechanics::{effects, history::first_combat_phase_of_the_turn, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::EXALTED,
        triggered(
            triggers::CREATURE_YOU_CONTROL_ATTACKS_ALONE,
            effects::untap_it_and_add_a_combat_phase,
            "Whenever a creature you control attacks alone, if it's the first combat phase of the turn, untap that creature. After this phase, there is an additional combat phase.",
        )
        .condition(first_combat_phase_of_the_turn),
    ],
    ..oracle::FINEST_HOUR
};
