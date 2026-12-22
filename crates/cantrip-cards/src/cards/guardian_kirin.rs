use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::ANOTHER_CREATURE_YOU_CONTROL_DIES;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        triggered(
            ANOTHER_CREATURE_YOU_CONTROL_DIES,
            effects::plus_one_counter_on_this,
            "Whenever another creature you control dies, put a +1/+1 counter on this creature.",
        ),
    ],
    ..oracle::GUARDIAN_KIRIN
};
