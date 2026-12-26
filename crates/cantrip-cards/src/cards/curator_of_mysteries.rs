use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::{self, cycling};
use cantrip_oracle as oracle;

/// "Whenever you cycle or discard another card": cycling discards the card (CR 702.29a), so the one discard event triggers it once for
/// a cycled card (CR 702.29d). The ability works on the battlefield only, where this creature is never the card discarded, so "another"
/// needs no check of its own.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_DISCARD,
            effects::scry_one,
            "Whenever you cycle or discard another card, scry 1.",
        ),
        cycling(mana("{U}"), "Cycling {U} ({U}, Discard this card: Draw a card.)"),
    ],
    ..oracle::CURATOR_OF_MYSTERIES
};
