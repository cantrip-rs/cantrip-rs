use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::THIS_DIES};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        tokens::create_insects::<7>,
        "When this creature dies, create seven 1/1 green Insect creature tokens.",
    )],
    ..oracle::SYMBIOTIC_WURM
};

pub static EXTRA: &[&CardDef] = &[&tokens::INSECT];
