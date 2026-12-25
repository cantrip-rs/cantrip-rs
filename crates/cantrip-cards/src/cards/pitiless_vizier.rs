use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::YOU_DISCARD};
use cantrip_oracle as oracle;

/// "Whenever you cycle or discard a card, this creature gains indestructible until end of turn." (CR 702.29d, 603.2, 611.2a).
/// Cycling discards the card too, and the discard is one event, so one trigger each time (CR 702.29d).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOU_DISCARD,
        effects::this_gains_indestructible,
        "Whenever you cycle or discard a card, this creature gains indestructible until end of turn.",
    )],
    ..oracle::PITILESS_VIZIER
};
