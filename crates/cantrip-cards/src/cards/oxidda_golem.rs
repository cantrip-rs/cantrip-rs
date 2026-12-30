use cantrip_api::*;
use cantrip_mechanics::{affinity, lands};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { own_cost_changes: &[affinity::for_land_type::<{ lands::sub(Subtype::Mountain) }>], ..oracle::OXIDDA_GOLEM };
