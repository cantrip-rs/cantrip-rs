use cantrip_api::*;
use cantrip_mechanics::{flashback, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], tokens::create_a_squirrel),
    ways: &[flashback::way(cost("{1}{G}"), "Flashback {1}{G}")],
    ..oracle::CHATTER_OF_THE_SQUIRREL
};

pub static EXTRA: &[&CardDef] = &[&tokens::SQUIRREL];
