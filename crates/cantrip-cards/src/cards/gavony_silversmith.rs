use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
        THIS_ENTERS,
        effects::plus_one_counter_on_each_target,
        "When this creature enters, put a +1/+1 counter on each of up to two target creatures.",
    )
    .targets(&[targets::CREATURE.between(0, 2)]),
    ],
    ..oracle::GAVONY_SILVERSMITH
};
