use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL_FROM_OUTSIDE_YOUR_HAND,
        tokens::create_a_food_token,
        "Paradox \u{2014} Whenever you cast a spell from anywhere other than your hand, create a Food token.",
    )],
    ..oracle::GRAHAM_OBRIEN
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];
