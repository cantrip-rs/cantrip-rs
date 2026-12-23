use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{U}").and(sacrifice(1, targets::filters::creature)),
        |g, item| effects::discard_then_draw(g, item, 1),
        "{U}, Sacrifice a creature: Discard a card, then draw a card.",
    )],
    ..oracle::DROWNED_RUSALKA
};
