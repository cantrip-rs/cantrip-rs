use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{U}, {T}").and(SACRIFICE_THIS), |g, item| effects::draw(g, item, 2), "{1}{U}, {T}, Sacrifice this artifact: Draw two cards.")],
    ..oracle::COURIERS_CAPSULE
};
