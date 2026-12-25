use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { preventions: &[prevention::ALL_COMBAT_DAMAGE_TO_THIS], ..oracle::EVERDAWN_CHAMPION };
