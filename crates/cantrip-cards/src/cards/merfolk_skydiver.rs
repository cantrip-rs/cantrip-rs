use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, put a +1/+1 counter on target creature you control." (CR 603.6a, 122.1a): itself is a legal target.
/// "{3}{G}{U}: Proliferate." (CR 701.34a.)
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::plus_one_counters_on_target::<1>,
            "When this creature enters, put a +1/+1 counter on target creature you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
        ability(cost("{3}{G}{U}"), effects::proliferate, "{3}{G}{U}: Proliferate."),
    ],
    ..oracle::MERFOLK_SKYDIVER
};
