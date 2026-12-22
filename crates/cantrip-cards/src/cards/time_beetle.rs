use cantrip_api::*;
use cantrip_mechanics::{time_travel::time_travel, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        time_travel,
        "Parallel Universe \u{2014} Whenever this creature deals combat damage to a player, time travel.",
    )],
    ..oracle::TIME_BEETLE
};
