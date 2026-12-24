use cantrip_api::*;
use cantrip_mechanics::{afterlife, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        block_allowance(1, "This creature can block an additional creature each combat."),
        afterlife::trigger::<1>("Afterlife 1 (When this creature dies, create a 1/1 white and black Spirit creature token with flying.)"),
    ],
    ..oracle::KNIGHT_OF_SORROWS
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_BLACK_FLYING_SPIRIT];
