use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Sleight of Hand - {8}: Draw two cards." (CR 207.2d, 602.2, 121.1): the flavor words have no rules meaning of their own; the
/// activated ability is the mana cost and the draw.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{8}"), |g, item| effects::draw(g, item, 2), "Sleight of Hand — {8}: Draw two cards.")],
    ..oracle::TYMORAS_INVOKER
};
