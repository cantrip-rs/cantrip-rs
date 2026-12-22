use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_OR_ANOTHER_CREATURE_YOU_CONTROL_DIES,
            effects::plus_one_counter_on_target,
            "Whenever this creature or another creature you control dies, put a +1/+1 counter on target creature you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    ..oracle::ODRICS_OUTRIDER
};
