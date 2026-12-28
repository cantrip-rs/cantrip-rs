use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{7}{U}, {T}, Sacrifice this creature: Draw three cards." (CR 602.2b, 701.21a, 121.1): the mana, the tap and the sacrifice are all
/// paid as the cost, so the creature is gone before the draw can be responded to.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{7}{U}").and(TAP).and(SACRIFICE_THIS),
        |g, item| effects::draw(g, item, 3),
        "{7}{U}, {T}, Sacrifice this creature: Draw three cards.",
    )],
    ..oracle::SHORE_KEEPER
};
