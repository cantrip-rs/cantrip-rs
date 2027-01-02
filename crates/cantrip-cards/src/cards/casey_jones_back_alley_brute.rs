use cantrip_api::*;
use cantrip_mechanics::triggers::{THIS_ATTACKS, you_put_plus_one_counters_on_a_creature_you_control};
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ATTACKS,
            effects::plus_one_counter_on_target,
            "Whenever Casey Jones attacks, put a +1/+1 counter on target attacking creature.",
        )
        .targets(&[targets::ATTACKING_CREATURE]),
        // "Whenever you put one or more +1/+1 counters on a creature you control, Casey Jones deals that much damage to target
        // opponent" (CR 122.6, 603.2c): the number put is the trigger's data, read by `damage_first_target_that_much`.
        triggered(
            when_asked(EventMask::COUNTERS, you_put_plus_one_counters_on_a_creature_you_control),
            effects::damage_first_target_that_much,
            "Whenever you put one or more +1/+1 counters on a creature you control, Casey Jones deals that much damage to target opponent.",
        )
        .targets(&[targets::OPPONENT]),
    ],
    ..oracle::CASEY_JONES_BACK_ALLEY_BRUTE
};
