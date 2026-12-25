use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::YOU_DISCARD};
use cantrip_oracle as oracle;

/// Cycling discards the card as its cost (CR 702.29a): that one discard is one event, so the trigger fires once for it.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOU_DISCARD,
        effects::this_gets_and_cant_be_blocked_this_turn::<1, 0>,
        "Whenever you cycle or discard a card, this creature gets +1/+0 until end of turn and can't be blocked this turn.",
    )],
    ..oracle::CUNNING_SURVIVOR
};
