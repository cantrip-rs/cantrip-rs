use cantrip_api::*;
use cantrip_mechanics::{regenerate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{G}"), regenerate::enchanted_creature, "{1}{G}: Regenerate enchanted creature.")],
    enchant: Some(targets::CREATURE),
    ..oracle::JOLRAELS_FAVOR
};
