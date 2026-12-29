use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        |g, item| tokens::create_tokens_equal_to_devotion(g, item, Color::White, &tokens::SOLDIER),
        "When this creature enters, create a number of 1/1 white Soldier creature tokens equal to your devotion to white.",
    )],
    ..oracle::EVANGEL_OF_HELIOD
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
