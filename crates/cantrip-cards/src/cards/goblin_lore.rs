use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// Goblin Lore's spell: "Draw four cards, then discard three cards at random."
pub static CARD: CardDef = CardDef { spell: spell(&[], effects::draw_then_discard_at_random::<4, 3>), ..oracle::GOBLIN_LORE };
