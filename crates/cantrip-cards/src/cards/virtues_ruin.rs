use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { spell: spell(&[], effects::destroy_all_creatures_of_color::<{ Color::White as u8 }>), ..oracle::VIRTUES_RUIN };
