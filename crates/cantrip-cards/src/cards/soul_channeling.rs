use cantrip_api::*;
use cantrip_mechanics::{regenerate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(life(2), regenerate::enchanted_creature, "Pay 2 life: Regenerate enchanted creature.")],
    enchant: Some(targets::CREATURE),
    ..oracle::SOUL_CHANNELING
};
