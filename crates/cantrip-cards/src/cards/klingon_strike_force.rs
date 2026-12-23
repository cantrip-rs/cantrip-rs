use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// Trample and haste are core keywords read from the characteristics. "When this creature dies, it deals 2 damage to each
/// opponent" (CR 120.3, 603.10a): one damage event for each opponent still in the game, dealt by the creature as it last
/// existed on the battlefield (CR 113.7a).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_DIES, effects::damage_each_opponent_n::<2>, "When this creature dies, it deals 2 damage to each opponent.")],
    ..oracle::KLINGON_STRIKE_FORCE
};
