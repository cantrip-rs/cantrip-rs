use cantrip_api::*;
use cantrip_mechanics::{flashback, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], tokens::create_zombies::<2>),
    ways: &[flashback::way(cost("{5}{B}{B}"), "Flashback {5}{B}{B}")],
    ..oracle::MOAN_OF_THE_UNHALLOWED
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
