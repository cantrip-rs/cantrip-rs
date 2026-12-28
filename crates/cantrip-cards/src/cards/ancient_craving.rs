use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "You draw three cards and you lose 3 life." (CR 121.1, 119.3)
pub static CARD: CardDef = CardDef { spell: spell(&[], effects::draw_three_cards_and_lose_3_life), ..oracle::ANCIENT_CRAVING };
