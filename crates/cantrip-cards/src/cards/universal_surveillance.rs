use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Draw X cards." (CR 107.3, 121.1): X is the value announced as the spell was cast (CR 107.3a). Improvise is the card's
/// JSON flag (CR 702.126).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| effects::draw(g, item, item.x)),
    ..oracle::UNIVERSAL_SURVEILLANCE
};
