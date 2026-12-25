use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        tokens::create_a_thopter,
        "When this creature dies, create a 1/1 colorless Thopter artifact creature token with flying.",
    )],
    ..oracle::FILIGREE_CRAWLER
};

pub static EXTRA: &[&CardDef] = &[&tokens::THOPTER];
