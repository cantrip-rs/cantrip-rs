use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::YOU_GET_ENERGY};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            YOU_GET_ENERGY,
            effects::plus_one_counters_on_target::<1>,
            "Whenever you get one or more {E} (energy counters), put a +1/+1 counter on target creature you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
        ability(cost("{4}, {T}"), effects::you_get_energy::<1>, "{4}, {T}: You get {E}."),
    ],
    ..oracle::FABRICATION_MODULE
};
