use cantrip_api::*;
use cantrip_mechanics::{exile_and_return_targets, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL.between(0, 2)], exile_and_return_targets),
    ..oracle::DISPLACE
};
