use cantrip_api::*;
use cantrip_mechanics::{flashback, tokens};
use cantrip_oracle as oracle;

/// "Create a 2/2 black Zombie creature token." (CR 111.1): `tokens::create_zombies`.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], tokens::create_zombies::<1>),
    ways: &[flashback::way(cost("{4}{U}"), "Flashback {4}{U}")],
    ..oracle::REAP_THE_SEAGRAF
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
