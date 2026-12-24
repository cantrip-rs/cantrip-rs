use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        tokens::create_a_goat,
        "When this creature dies, create a 0/1 white Goat creature token.",
    )],
    ..oracle::DISCORDANT_PIPER
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOAT];
