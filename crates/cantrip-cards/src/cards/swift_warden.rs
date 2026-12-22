use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, target Merfolk you control gains hexproof until end of turn" (CR 702.11b, 611.2a): the target may be
/// this Warden itself, since it is a Merfolk. It does nothing if the target is no longer legal (CR 608.2b).
/// Flash is the card's keyword (CR 702.8), which the card data gives.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::first_target_gains_hexproof,
        "When this creature enters, target Merfolk you control gains hexproof until end of turn.",
    )
    .targets(&[target(targets::permanent_of_subtype_you_control::<{ lands::sub(Subtype::Merfolk) }>)])],
    ..oracle::SWIFT_WARDEN
};
