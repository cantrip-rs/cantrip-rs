use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::THIS_ENTERS_OR_LEAVES};
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS_OR_LEAVES,
        tokens::create_a_food_token,
        "When this creature enters or leaves the battlefield, create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")",
    )],
    ..oracle::BRANDYWINE_FARMER
};
