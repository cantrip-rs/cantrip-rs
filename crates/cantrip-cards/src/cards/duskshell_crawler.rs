use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::statics;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
        triggers::THIS_ENTERS,
        effects::plus_one_counter_on_target,
        "When this creature enters, put a +1/+1 counter on target creature.",
    )
    .targets(&[targets::CREATURE]),
    ],
    statics: &[
        static_ability(
        Layer::Ability,
        statics::your_creatures_with_plus_one_counters,
        statics::have_trample,
        "Each creature you control with a +1/+1 counter on it has trample. (It can deal excess combat damage to the player or planeswalker it's attacking.)",
    ),
    ],
    ..oracle::DUSKSHELL_CRAWLER
};
