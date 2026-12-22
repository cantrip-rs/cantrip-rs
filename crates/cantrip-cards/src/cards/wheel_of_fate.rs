use cantrip_api::*;
use cantrip_mechanics::{effects, suspend};
use cantrip_oracle as oracle;

/// "Each player discards their hand, then draws seven cards." It has no mana cost, so its only cast is suspend 4 for {1}{R}
/// (CR 702.62a), and the free cast at the last upkeep.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::each_player_discards_hand_then_draws_seven),
    abilities: &[suspend::ability(mana("{1}{R}"), "Suspend 4\u{2014}{1}{R}")],
    suspend: Some(SuspendDef { count: 4, cost: mana("{1}{R}") }),
    ..oracle::WHEEL_OF_FATE
};
