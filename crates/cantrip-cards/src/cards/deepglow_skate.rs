use cantrip_api::*;
use cantrip_mechanics::{double, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, double the number of each kind of counter on any number of target permanents." (CR 701.10e)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        double::each_kind_of_counter_on_each_target,
        "When this creature enters, double the number of each kind of counter on any number of target permanents.",
    )
    .targets(&[targets::PERMANENT.between(0, TargetSpec::ANY_NUMBER)])],
    ..oracle::DEEPGLOW_SKATE
};
