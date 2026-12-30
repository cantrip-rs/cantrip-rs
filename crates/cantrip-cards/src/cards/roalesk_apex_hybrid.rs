use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::plus_one_counters_on_target::<2>,
            "When Roalesk enters, put two +1/+1 counters on another target creature you control.",
        )
        .targets(&[targets::OTHER_CREATURE_YOU_CONTROL]),
        triggered(
            triggers::THIS_DIES,
            effects::proliferate_twice,
            "When Roalesk dies, proliferate, then proliferate again. (Choose any number of permanents and/or players, then give each another counter of each kind already there. Then do it again.)",
        ),
    ],
    ..oracle::ROALESK_APEX_HYBRID
};
