use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever another Merfolk you control enters, put a +1/+1 counter on target Merfolk you control." (CR 603.6a, 115.1, 122.1a):
/// the trigger is the `triggers::another_of_subtype_you_control_enters` event for Merfolk (this creature is not "another"); the
/// target is any Merfolk you control, the one that entered included (`targets::permanent_of_subtype_you_control`).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Merfolk) }>),
        effects::plus_one_counter_on_target,
        "Whenever another Merfolk you control enters, put a +1/+1 counter on target Merfolk you control.",
    )
    .targets(&[target(targets::permanent_of_subtype_you_control::<{ lands::sub(Subtype::Merfolk) }>)])],
    ..oracle::DEEPROOT_ELITE
};
