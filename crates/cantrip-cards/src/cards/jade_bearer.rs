use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, put a +1/+1 counter on another target Merfolk you control." (CR 603.1, 115.1, 122.1a): the target is a
/// Merfolk you control other than this creature (`targets::another_permanent_of_subtype_you_control`); it is put on the stack with
/// the trigger, and an illegal target does nothing (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::plus_one_counter_on_target,
        "When this creature enters, put a +1/+1 counter on another target Merfolk you control.",
    )
    .targets(&[target(targets::another_permanent_of_subtype_you_control::<{ lands::sub(Subtype::Merfolk) }>)])],
    ..oracle::JADE_BEARER
};
