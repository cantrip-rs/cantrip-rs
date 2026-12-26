use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Scry 4, then draw two cards." (CR 701.22a, 121.1).
pub static CARD: CardDef = CardDef { spell: spell(&[], effects::scry_then_draw_two::<4>), ..oracle::FORESEE };
