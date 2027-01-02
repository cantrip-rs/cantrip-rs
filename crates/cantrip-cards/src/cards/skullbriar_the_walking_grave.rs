use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        effects::plus_one_counter_on_this,
        "Whenever Skullbriar deals combat damage to a player, put a +1/+1 counter on it.",
    )],
    // "Counters remain on Skullbriar as it moves to any zone other than a player's hand or library." (CR 122.2, 101.1)
    counters_remain: true,
    ..oracle::SKULLBRIAR_THE_WALKING_GRAVE
};
