use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cycle another card, put a +1/+1 counter on this creature." (CR 702.29c, 122.1a). The ability works only on the
/// battlefield, where this creature is never the card being cycled, so "another" needs no check of its own.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOU_CYCLE_A_CARD, effects::plus_one_counter_on_this, "Whenever you cycle another card, put a +1/+1 counter on this creature."),
        triggers::cycling(mana("{1}"), "Cycling {1} ({1}, Discard this card: Draw a card.)"),
    ],
    ..oracle::FLOURISHING_FOX
};
