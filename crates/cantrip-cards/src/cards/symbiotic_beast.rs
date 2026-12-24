use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::THIS_DIES};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        tokens::create_insects::<4>,
        "When this creature dies, create four 1/1 green Insect creature tokens.",
    )],
    ..oracle::SYMBIOTIC_BEAST
};

pub static EXTRA: &[&CardDef] = &[&tokens::INSECT];
