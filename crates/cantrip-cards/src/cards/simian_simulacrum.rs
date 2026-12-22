use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers, unearth};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::plus_one_counters_on_target::<2>,
            "When this creature enters, put two +1/+1 counters on target creature you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
        unearth::ability(mana("{2}{G}{G}"), "Unearth {2}{G}{G}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::SIMIAN_SIMULACRUM
};
