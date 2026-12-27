use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Each opponent mills fourteen cards." (CR 701.17a): every opponent mills fourteen. "When you cycle this card, each opponent mills four
/// cards." is the cycling trigger, which mills four for each opponent when it resolves. Cycling is CR 702.29a.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::each_opponent_mills::<14>),
    abilities: &[
        triggers::cycling(mana("{1}{U}"), "Cycling {1}{U} ({1}{U}, Discard this card: Draw a card.)"),
        triggered(triggers::YOU_CYCLE_THIS_CARD, effects::each_opponent_mills::<4>, "When you cycle this card, each opponent mills four cards."),
    ],
    ..oracle::FRACTURED_SANITY
};
