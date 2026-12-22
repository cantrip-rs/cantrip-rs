use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Lifelink",
    ],
    abilities: &[
        triggered(
            triggers::ANOTHER_CREATURE_DIES,
            effects::plus_one_counter_on_this,
            "Whenever another creature dies, put a +1/+1 counter on Thanos.",
        ),
    ],
    ..oracle::THANOS_DEATHS_CONSORT
};
