use cantrip_api::*;
use cantrip_mechanics::{flashback, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], tokens::create_white_flying_spirits::<2>),
    ways: &[flashback::way(cost("{1}{B}"), "Flashback {1}{B}")],
    ..oracle::LINGERING_SOULS
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
