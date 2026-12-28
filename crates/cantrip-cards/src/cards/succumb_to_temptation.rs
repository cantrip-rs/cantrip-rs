use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "You draw two cards and you lose 2 life." (CR 121.1, 119.3): one sentence; the shared helper draws, then loses the life.
pub static CARD: CardDef = CardDef { spell: spell(&[], effects::draw_two_cards_and_lose_2_life), ..oracle::SUCCUMB_TO_TEMPTATION };
