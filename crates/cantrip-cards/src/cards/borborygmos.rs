use cantrip_api::*;
use cantrip_mechanics::{effects::plus_one_counter_on_each_creature_you_control, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT};
use cantrip_oracle as oracle;

/// "Whenever Borborygmos deals combat damage to a player, put a +1/+1 counter on each creature you control." Each of those
/// creatures is counted when the ability resolves (CR 122.1, 608.2), Borborygmos included. Excess trample damage assigned
/// to the player is combat damage to that player (CR 702.19b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT, plus_one_counter_on_each_creature_you_control,
        "Whenever Borborygmos deals combat damage to a player, put a +1/+1 counter on each creature you control.")],
    ..oracle::BORBORYGMOS
};
