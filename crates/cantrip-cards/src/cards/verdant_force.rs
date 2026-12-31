use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_UPKEEP,
        tokens::create_a_saproling,
        "At the beginning of each upkeep, create a 1/1 green Saproling creature token.",
    )],
    ..oracle::VERDANT_FORCE
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
