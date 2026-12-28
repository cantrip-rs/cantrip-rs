use cantrip_api::*;
use cantrip_mechanics::{mana, targets, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        |g, item| tokens::investigate(g, item.controller),
        "When this Aura enters, investigate.",
    )],
    statics: &[mana::ENCHANTED_LAND_HAS_TAP_ADD_TWO_ANY_ONE_COLOR],
    delayed: &[mana::TAP_ADD_TWO_ANY_ONE_COLOR],
    enchant: Some(targets::LAND),
    ..oracle::WEIRDING_WOOD
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
