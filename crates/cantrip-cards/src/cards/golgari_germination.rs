use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::NONTOKEN_CREATURE_YOU_CONTROL_DIES,
        tokens::create_a_saproling,
        "Whenever a nontoken creature you control dies, create a 1/1 green Saproling creature token.",
    )],
    ..oracle::GOLGARI_GERMINATION
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
