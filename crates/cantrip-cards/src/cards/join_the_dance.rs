use cantrip_api::*;
use cantrip_mechanics::{flashback, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], tokens::create_humans::<2>),
    ways: &[flashback::way(cost("{3}{G}{W}"), "Flashback {3}{G}{W}")],
    ..oracle::JOIN_THE_DANCE
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN];
