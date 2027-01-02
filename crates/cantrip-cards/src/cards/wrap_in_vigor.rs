use cantrip_api::*;
use cantrip_mechanics::regenerate;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { spell: spell(&[], regenerate::each_creature_you_control), ..oracle::WRAP_IN_VIGOR };
