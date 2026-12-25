use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}{U}, {T}"), |g, item| effects::draw(g, item, 1), "{3}{U}, {T}: Draw a card.")],
    ..oracle::SCEPTER_OF_INSIGHT
};
