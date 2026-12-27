use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cycle or discard another card, this creature gets +2/+1 until end of turn." (CR 603.1, 701.9a, 702.29a): cycling a card
/// is discarding it, so one trigger covers both. This creature is on the battlefield, so it cannot be the card discarded: "another"
/// is never a card discarded by this trigger. Cycling {B} is CR 702.29a.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOU_DISCARD, effects::this_gets::<2, 1>, "Whenever you cycle or discard another card, this creature gets +2/+1 until end of turn."),
        triggers::cycling(mana("{B}"), "Cycling {B} ({B}, Discard this card: Draw a card.)"),
    ],
    ..oracle::HORROR_OF_THE_BROKEN_LANDS
};
