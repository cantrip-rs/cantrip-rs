use cantrip_api::*;
use cantrip_mechanics::{flashback, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], tokens::create_6_6_wurms::<3>),
    ways: &[flashback::way(cost("{9}{G}{G}{G}"), "Flashback {9}{G}{G}{G}")],
    ..oracle::CRUSH_OF_WURMS
};

pub static EXTRA: &[&CardDef] = &[&tokens::WURM_6_6];
