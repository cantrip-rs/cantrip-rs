use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}").and(sacrifice(1, targets::filters::creature)), |g, item| effects::draw(g, item, 1), "{3}, Sacrifice a creature: Draw a card.")],
    ..oracle::CARNAGE_ALTAR
};
