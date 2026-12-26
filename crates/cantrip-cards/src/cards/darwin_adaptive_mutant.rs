use cantrip_api::*;
use cantrip_mechanics::{effects, evolve};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        evolve::EVOLVE,
        ability(
            remove_counters(CounterKind::PlusOne, 2),
            effects::this_gains_indestructible,
            "Remove two +1/+1 counters from Darwin: He gains indestructible until end of turn. (Damage and effects that say \"destroy\" don't destroy him.)",
        ),
    ],
    ..oracle::DARWIN_ADAPTIVE_MUTANT
};
