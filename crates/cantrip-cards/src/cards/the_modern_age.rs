use cantrip_api::*;
use cantrip_mechanics::{effects, exile_this_then_return_it_transformed};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, effects::loot, "I, II \u{2014} Draw a card, then discard a card."),
        chapter(2, effects::loot, "I, II \u{2014} Draw a card, then discard a card."),
        chapter(3, exile_this_then_return_it_transformed, "III \u{2014} Exile this Saga, then return it to the battlefield transformed under your control."),
    ],
    ..oracle::THE_MODERN_AGE
};
