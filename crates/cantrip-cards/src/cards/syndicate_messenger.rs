use cantrip_api::*;
use cantrip_mechanics::{afterlife, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[afterlife::trigger::<1>("Afterlife 1 (When this creature dies, create a 1/1 white and black Spirit creature token with flying.)")],
    ..oracle::SYNDICATE_MESSENGER
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_BLACK_FLYING_SPIRIT];
