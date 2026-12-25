use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}, {T}").and(sacrifice(1, targets::filters::creature)), |g, item| effects::draw(g, item, 1), "{2}, {T}, Sacrifice a creature: Draw a card.")],
    ..oracle::PHYREXIAN_VAULT
};
