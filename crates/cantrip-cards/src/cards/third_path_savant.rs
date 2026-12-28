use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{7}: Draw two cards." (CR 602.2, 121.1): the mana is the whole cost, and the draw is the ability's only instruction.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{7}"), |g, item| effects::draw(g, item, 2), "{7}: Draw two cards.")],
    ..oracle::THIRD_PATH_SAVANT
};
