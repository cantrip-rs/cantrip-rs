use cantrip_api::*;
use cantrip_mechanics::{effects, ferocious, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        |g, item| effects::draw(g, item, 1),
        "At the beginning of your upkeep, if you control a creature with power 4 or greater, draw a card.",
    )
    .condition(ferocious::you_control_asked)],
    ..oracle::COLOSSAL_MAJESTY
};
