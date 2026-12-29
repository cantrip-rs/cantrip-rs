use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, each opponent loses 2 life and you gain 2 life" (CR 603.6c, 119.3).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        effects::each_opponent_loses_life_you_gain_life::<2>,
        "When this creature dies, each opponent loses 2 life and you gain 2 life.",
    )],
    ..oracle::BROTHERHOOD_PATRIARCH
};
