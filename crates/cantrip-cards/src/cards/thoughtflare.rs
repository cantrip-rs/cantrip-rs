use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// Thoughtflare's spell: "Draw four cards, then discard two cards."
pub static CARD: CardDef = CardDef { spell: spell(&[], effects::draw_then_discard::<4, 2>), ..oracle::THOUGHTFLARE };
