use cantrip_api::*;
use cantrip_mechanics::{fabricate, tokens};
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::SERVO];

pub static CARD: CardDef = CardDef {
    abilities: &[fabricate::TRIGGER_1],
    ..oracle::ACCOMPLISHED_AUTOMATON
};
