use cantrip_api::*;
use cantrip_mechanics::{copy, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_YOUR_FIRST_INSTANT_OR_SORCERY,
        copy::copy_the_cast_spell,
        "Whenever you cast your first instant or sorcery spell each turn, copy that spell. You may choose new targets for the copy.",
    )],
    ..oracle::DOUBLE_VISION
};
