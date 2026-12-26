use cantrip_api::*;
use cantrip_mechanics::{exile_and_return_target_0_under_your_control, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], exile_and_return_target_0_under_your_control),
    ..oracle::CLOUDSHIFT
};
