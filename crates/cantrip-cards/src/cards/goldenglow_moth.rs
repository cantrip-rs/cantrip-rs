use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature blocks, you may gain 4 life." (CR 509.3a, 603.2, 119.3, 608.2d): asked on the trigger's resolution.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BLOCKS,
        effects::may_gain_life_amount::<4>,
        "Whenever this creature blocks, you may gain 4 life.",
    )],
    ..oracle::GOLDENGLOW_MOTH
};
