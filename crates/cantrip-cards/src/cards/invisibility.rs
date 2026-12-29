use cantrip_api::*;
use cantrip_mechanics::{combat, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    block_rules: &[combat::attached_creature_cant_be_blocked_except_by_walls],
    enchant: Some(targets::CREATURE),
    ..oracle::INVISIBILITY
};
