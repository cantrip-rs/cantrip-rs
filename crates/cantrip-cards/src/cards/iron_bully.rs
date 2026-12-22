use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Menace (This creature can't be blocked except by two or more creatures.)",
    ],
    abilities: &[
        triggered(
        triggers::THIS_ENTERS,
        effects::plus_one_counter_on_target,
        "When this creature enters, put a +1/+1 counter on target creature.",
    )
    .targets(&[targets::CREATURE]),
    ],
    ..oracle::IRON_BULLY
};
