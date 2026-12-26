use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        tokens::create_a_human_warrior,
        "When this creature dies, create a 1/1 white Human Warrior creature token.",
    )],
    ..oracle::BESKIR_SHIELDMATE
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_WARRIOR_1_1_WHITE];
