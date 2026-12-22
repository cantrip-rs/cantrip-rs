use cantrip_api::*;
use cantrip_mechanics::{blitz, effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::two_plus_one_counters_on_target, "When this creature enters, put two +1/+1 counters on target creature.")
            .targets(&[targets::CREATURE]),
    ],
    ways: &[blitz::way(mana("{3}{G}"), "Blitz {3}{G}")],
    end_step_riders: blitz::RIDERS,
    delayed: blitz::DELAYED,
    statics: &[blitz::HASTE_AND_DRAW],
    ..oracle::CALDAIA_STRONGARM
};
