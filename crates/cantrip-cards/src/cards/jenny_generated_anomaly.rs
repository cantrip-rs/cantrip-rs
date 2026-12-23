use cantrip_api::*;
use cantrip_mechanics::{explore, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        |g, item| explore(g, item.object),
        "Whenever Jenny deals combat damage to a player, it explores.",
    )],
    ..oracle::JENNY_GENERATED_ANOMALY
};
