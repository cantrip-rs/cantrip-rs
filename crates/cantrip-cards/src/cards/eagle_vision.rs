use cantrip_api::*;
use cantrip_mechanics::{effects, freerunning};
use cantrip_oracle as oracle;

/// "Draw three cards." (CR 121.1): three cards to the spell's controller and nobody else, the shared `effects::draw` that
/// Harmonize and Lessons from Life print too.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| effects::draw(g, item, 3)),
    ways: &[freerunning::way(mana("{1}{U}"), "Freerunning {1}{U}")],
    ..oracle::EAGLE_VISION
};
