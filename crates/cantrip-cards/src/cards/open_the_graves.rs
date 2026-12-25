use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::NONTOKEN_CREATURE_YOU_CONTROL_DIES,
        tokens::create_zombies::<1>,
        "Whenever a nontoken creature you control dies, create a 2/2 black Zombie creature token.",
    )],
    ..oracle::OPEN_THE_GRAVES
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
