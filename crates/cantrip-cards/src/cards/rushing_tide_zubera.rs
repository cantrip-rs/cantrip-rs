use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers::THIS_DIES};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        |g, item| effects::draw(g, item, 3),
        "When this creature dies, if 4 or more damage was dealt to it this turn, draw three cards.",
    )
    .condition(history::this_was_dealt_at_least_this_turn::<4>)],
    ..oracle::RUSHING_TIDE_ZUBERA
};
