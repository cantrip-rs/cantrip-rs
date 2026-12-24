use cantrip_api::*;
use cantrip_mechanics::{effects, modular, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(modular::enters::<1>),
    abilities: &[
        ability(
            TAP.and(remove_any_number_of_counters(CounterKind::PlusOne)),
            effects::damage_first_target_x,
            "{T}, Remove X +1/+1 counters from this creature: It deals X damage to target attacking or blocking creature.",
        )
        .targets(&[targets::ATTACKING_OR_BLOCKING_CREATURE]),
        modular::TRIGGER,
    ],
    ..oracle::ARCBOUND_JAVELINEER
};
