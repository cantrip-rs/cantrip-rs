use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}").and(TAP), |g, item| effects::draw(g, item, 1), "{3}, {T}: Draw a card.")],
    ..oracle::ARCANE_ENCYCLOPEDIA
};
