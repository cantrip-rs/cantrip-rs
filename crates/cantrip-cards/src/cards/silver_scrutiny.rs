use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "You may cast this spell as though it had flash if X is 3 or less" (CR 601.3b) and "Draw X cards" (CR 107.3a, 121.1).
pub static CARD: CardDef = CardDef {
    flash_if_x_at_most: Some(3),
    spell: spell(&[], |g, item| effects::draw(g, item, item.x)),
    ..oracle::SILVER_SCRUTINY
};
