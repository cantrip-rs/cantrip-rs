use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever another creature you control enters, each opponent loses 1 life." (CR 603.2, 603.6a, 119.3)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_CREATURE_YOU_CONTROL_ENTERS,
        effects::each_opponent_loses_1_life,
        "Whenever another creature you control enters, each opponent loses 1 life.",
    )],
    ..oracle::CORPSE_KNIGHT
};
