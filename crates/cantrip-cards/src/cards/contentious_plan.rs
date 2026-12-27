use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Proliferate. Draw a card." (CR 701.34a, 121.1.)
pub static CARD: CardDef = CardDef { spell: spell(&[], effects::proliferate_then_draw_a_card), ..oracle::CONTENTIOUS_PLAN };
