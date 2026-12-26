use cantrip_api::*;
use cantrip_mechanics::{flashback, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], tokens::create_6_6_wurms::<1>),
    ways: &[flashback::way(cost("{3}{G}"), "Flashback {3}{G}")],
    ..oracle::ROAR_OF_THE_WURM
};

pub static EXTRA: &[&CardDef] = &[&tokens::WURM_6_6];
