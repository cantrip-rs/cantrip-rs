use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { spell: spell(&[], effects::destroy_all_creatures_of_color::<{ Color::Green as u8 }>), ..oracle::NATURES_RUIN };
