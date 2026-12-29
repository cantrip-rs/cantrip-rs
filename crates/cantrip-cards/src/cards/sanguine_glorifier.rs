use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, put a +1/+1 counter on another target Vampire you control." (CR 603.6a, 122.1): the target is chosen
/// as the ability goes on the stack; this creature is never the target.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::plus_one_counter_on_target,
        "When this creature enters, put a +1/+1 counter on another target Vampire you control.",
    )
    .targets(&[target(targets::another_permanent_of_subtype_you_control::<{ lands::sub(Subtype::Vampire) }>)])],
    ..oracle::SANGUINE_GLORIFIER
};
