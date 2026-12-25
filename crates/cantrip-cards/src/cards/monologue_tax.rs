use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::AN_OPPONENT_CASTS_THEIR_SECOND_SPELL,
        tokens::create_a_treasure,
        "Whenever an opponent casts their second spell each turn, you create a Treasure token.",
    )],
    ..oracle::MONOLOGUE_TAX
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
