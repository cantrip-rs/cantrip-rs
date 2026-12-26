use cantrip_api::*;
use cantrip_mechanics::{attach, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{U}{U}"), attach::attached_creature_phases_out, "{U}{U}: Enchanted creature phases out.")],
    enchant: Some(targets::CREATURE),
    ..oracle::VANISHING
};
