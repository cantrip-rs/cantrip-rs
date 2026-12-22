use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, put a +1/+1 counter on target Merfolk you control." (CR 603.1, 115.1, 122.1a): the target is any
/// Merfolk you control, this creature included (`targets::permanent_of_subtype_you_control`). Hexproof (CR 702.11) is the
/// printed keyword on the oracle card, not written again here.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::plus_one_counter_on_target,
        "When this creature enters, put a +1/+1 counter on target Merfolk you control.",
    )
    .targets(&[target(targets::permanent_of_subtype_you_control::<{ lands::sub(Subtype::Merfolk) }>)])],
    ..oracle::JADE_GUARDIAN
};
