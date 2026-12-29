use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Alliance — Whenever another creature you control enters, this creature deals 1 damage to each opponent." (CR 603.6a, 120.3):
/// alliance is an ability word with no rules meaning (CR 207.2c). The damage to all opponents is dealt together.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_CREATURE_YOU_CONTROL_ENTERS,
        effects::damage_each_opponent_n::<1>,
        "Alliance — Whenever another creature you control enters, this creature deals 1 damage to each opponent.",
    )],
    ..oracle::WITTY_ROASTMASTER
};
