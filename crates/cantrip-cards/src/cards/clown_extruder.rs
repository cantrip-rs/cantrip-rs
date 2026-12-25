use cantrip_api::*;
use cantrip_mechanics::{attractions, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[attractions::visit(tokens::create_a_clown_robot, "Visit — Create a 1/1 white Clown Robot artifact creature token.")],
    ..oracle::CLOWN_EXTRUDER
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLOWN_ROBOT];
