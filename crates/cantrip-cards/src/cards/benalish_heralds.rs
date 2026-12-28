use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{3}{U}, {T}: Draw a card." (CR 602.2b, 602.2): the tap is part of the cost, so the creature must be untapped to activate it.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}{U}").and(TAP), |g, item| effects::draw(g, item, 1), "{3}{U}, {T}: Draw a card.")],
    ..oracle::BENALISH_HERALDS
};
