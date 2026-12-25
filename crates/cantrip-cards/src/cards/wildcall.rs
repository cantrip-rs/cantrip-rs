use cantrip_api::*;
use cantrip_mechanics::manifest;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { spell: spell(&[], |g, item| manifest::manifest_then_plus_one_counters(g, item, item.x as i32)), ..oracle::WILDCALL };
