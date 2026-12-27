use cantrip_api::*;
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT;
use cantrip_mechanics::{combat, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    block_rules: &[combat::greater_power_cant_block_this],
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        tokens::create_that_many_treasures,
        "Whenever Ant-Man deals combat damage to a player, create that many Treasure tokens.",
    )],
    ..oracle::ANT_MAN_ELUSIVE_AVENGER
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
