use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::YOU_DISCARD};
use cantrip_oracle as oracle;

/// "Whenever you cycle or discard a card, target creature gains flying until end of turn." (CR 702.29d, 603.2, 608.2b, 611.2a, 702.9b):
/// cycling discards the card too, and the discard is one event, so one trigger each time (CR 702.29d).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOU_DISCARD,
        effects::first_target_gains_flying,
        "Whenever you cycle or discard a card, target creature gains flying until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::ZENITH_SEEKER
};
