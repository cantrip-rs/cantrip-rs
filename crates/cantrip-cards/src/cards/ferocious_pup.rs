use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, tokens::create_a_wolf, "When this creature enters, create a 2/2 green Wolf creature token.")],
    ..oracle::FEROCIOUS_PUP
};

pub static EXTRA: &[&CardDef] = &[&tokens::WOLF];
