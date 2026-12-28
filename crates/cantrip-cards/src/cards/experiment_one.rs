use cantrip_api::*;
use cantrip_mechanics::{evolve::EVOLVE, regenerate};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        EVOLVE,
        ability(
            remove_counters(CounterKind::PlusOne, 2),
            regenerate::this_effect,
            "Remove two +1/+1 counters from this creature: Regenerate it. (The next time this creature would be destroyed this turn, instead tap it, remove it from combat, and heal all damage on it.)",
        ),
    ],
    ..oracle::EXPERIMENT_ONE
};
