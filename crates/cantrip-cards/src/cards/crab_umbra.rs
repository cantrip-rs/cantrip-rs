use cantrip_api::*;
use cantrip_mechanics::{attach, targets, umbra_armor};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[ability(cost("{2}{U}"), attach::untap_enchanted, "{2}{U}: Untap enchanted creature.")],
    replacements: &[umbra_armor::UMBRA_ARMOR],
    ..oracle::CRAB_UMBRA
};
