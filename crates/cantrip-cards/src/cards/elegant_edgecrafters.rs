use cantrip_api::*;
use cantrip_mechanics::{combat, fabricate, tokens};
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::SERVO];

pub static CARD: CardDef = CardDef {
    abilities: &[fabricate::TRIGGER_2],
    block_rules: &[combat::power_two_or_less_cant_block],
    ..oracle::ELEGANT_EDGECRAFTERS
};
