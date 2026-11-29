use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_CREATURE_YOU_CONTROL_DIES,
        tokens::create_a_treasure,
        "Whenever another creature you control dies, create a Treasure token.",
    )],
    ..oracle::PITILESS_PLUNDERER
};
