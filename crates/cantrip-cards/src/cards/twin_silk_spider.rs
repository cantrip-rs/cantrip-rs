use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        tokens::create_a_1_2_spider,
        "When this creature enters, create a 1/2 green Spider creature token with reach.",
    )],
    ..oracle::TWIN_SILK_SPIDER
};

pub static EXTRA: &[&CardDef] = &[&tokens::SPIDER_1_2];
