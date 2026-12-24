use cantrip_api::*;
use cantrip_mechanics::{afterlife, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[afterlife::trigger::<2>("Afterlife 2 (When this creature dies, create two 1/1 white and black Spirit creature tokens with flying.)")],
    ..oracle::DEBTORS_TRANSPORT
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_BLACK_FLYING_SPIRIT];
