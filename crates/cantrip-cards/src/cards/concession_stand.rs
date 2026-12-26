use cantrip_api::*;
use cantrip_mechanics::{attractions, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[attractions::visit(tokens::create_a_food_token, "Visit — Create a Food token.")],
    ..oracle::CONCESSION_STAND
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];
