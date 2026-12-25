use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { spell: spell(&[], |g, item| effects::surveil(g, item, 5)), ..oracle::TAIGAMS_SCHEMING };
