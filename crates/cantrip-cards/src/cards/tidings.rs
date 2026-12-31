use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Draw four cards." (CR 121.1).
pub static CARD: CardDef = CardDef { spell: spell(&[], |g, item| effects::draw(g, item, 4)), ..oracle::TIDINGS };
