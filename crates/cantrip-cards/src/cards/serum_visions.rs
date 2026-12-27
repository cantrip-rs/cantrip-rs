use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { spell: spell(&[], effects::draw_a_card_then_scry::<2>), ..oracle::SERUM_VISIONS };
