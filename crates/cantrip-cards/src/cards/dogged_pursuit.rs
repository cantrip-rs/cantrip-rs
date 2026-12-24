use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::YOUR_END_STEP};
use cantrip_oracle as oracle;

/// "At the beginning of your end step, each opponent loses 1 life and you gain 1 life" (CR 119.3): the drain of
/// `effects::each_opponent_loses_1_life_you_gain_1`, once per your end step.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_END_STEP,
        effects::each_opponent_loses_1_life_you_gain_1,
        "At the beginning of your end step, each opponent loses 1 life and you gain 1 life.",
    )],
    ..oracle::DOGGED_PURSUIT
};
