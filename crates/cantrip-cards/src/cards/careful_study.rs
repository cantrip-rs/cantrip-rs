use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// Careful Study's spell: "Draw two cards, then discard two cards."
pub static CARD: CardDef = CardDef { spell: spell(&[], effects::draw_then_discard::<2, 2>), ..oracle::CAREFUL_STUDY };
