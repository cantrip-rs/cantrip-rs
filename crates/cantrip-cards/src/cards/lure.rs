use cantrip_api::*;
use cantrip_mechanics::{attach, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    block_requirements: &[attach::creatures_able_to_block_enchanted_creature_do_so],
    ..oracle::LURE
};
