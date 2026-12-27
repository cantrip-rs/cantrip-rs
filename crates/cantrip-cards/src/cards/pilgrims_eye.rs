use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { abilities: &[lands::ENTERS_MAY_FETCH_BASIC_TO_HAND], ..oracle::PILGRIMS_EYE };
