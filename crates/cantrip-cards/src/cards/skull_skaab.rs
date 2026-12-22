use cantrip_api::*;
use cantrip_mechanics::{exploit, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        exploit::EXPLOIT,
        triggered(
            exploit::CREATURE_YOU_CONTROL_EXPLOITS_A_NONTOKEN_CREATURE,
            tokens::create_zombies::<1>,
            "Whenever a creature you control exploits a nontoken creature, create a 2/2 black Zombie creature token.",
        ),
    ],
    ..oracle::SKULL_SKAAB
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
