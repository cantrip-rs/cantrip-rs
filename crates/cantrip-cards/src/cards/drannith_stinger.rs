use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cycle another card, this creature deals 1 damage to each opponent." (CR 702.29c, 120.3). The ability works only on
/// the battlefield, where this creature is never the card being cycled, so "another" needs no check of its own.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOU_CYCLE_A_CARD, effects::damage_each_opponent_n::<1>, "Whenever you cycle another card, this creature deals 1 damage to each opponent."),
        triggers::cycling(mana("{1}"), "Cycling {1} ({1}, Discard this card: Draw a card.)"),
    ],
    ..oracle::DRANNITH_STINGER
};
