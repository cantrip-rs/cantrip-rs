use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        |g, item| effects::draw(g, item, 1),
        "Whenever this creature attacks, if you control a Teferi planeswalker, draw a card.",
    )
    // "A Teferi planeswalker" is a permanent with the planeswalker type Teferi (CR 205.3j), whatever its name is.
    .condition(statics::you_control_a::<{ lands::sub(Subtype::Teferi) }>)],
    ..oracle::HISTORIAN_OF_ZHALFIR
};
