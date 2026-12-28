use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "As an additional cost to cast this spell, discard two cards." (CR 601.2b, 118.8) "Draw three cards." (CR 608.2c)
pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| effects::draw(g, item, 3)),
    additional_cost: Some(discard_cards(2)),
    ..oracle::CATHARTIC_REUNION
};
