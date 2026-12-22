use cantrip_api::*;
use cantrip_mechanics::{effects, exert};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[exert::as_it_attacks(
        |g, item| effects::draw(g, item, 1),
        "You may exert this creature as it attacks. When you do, draw a card.",
    )],
    ..oracle::WATCHFUL_NAGA
};
