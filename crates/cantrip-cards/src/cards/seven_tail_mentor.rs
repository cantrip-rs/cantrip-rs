use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_DIES,
        effects::plus_one_counter_on_target,
        "When this creature enters or dies, put a +1/+1 counter on target creature or Vehicle you control.",
    )
    .targets(&[targets::CREATURE_OR_VEHICLE_YOU_CONTROL])],
    ..oracle::SEVEN_TAIL_MENTOR
};
