use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::THIS_DIES};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        tokens::create_white_flying_spirits::<2>,
        "When this creature dies, create two 1/1 white Spirit creature tokens with flying.",
    )],
    ..oracle::MAUSOLEUM_GUARD
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
