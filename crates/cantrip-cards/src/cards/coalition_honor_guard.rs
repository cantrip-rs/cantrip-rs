use cantrip_api::*;
use cantrip_mechanics::targets::FLAGBEARERS_FIRST;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { target_demands: &[FLAGBEARERS_FIRST], ..oracle::COALITION_HONOR_GUARD };
