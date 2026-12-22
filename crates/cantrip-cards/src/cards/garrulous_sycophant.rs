use cantrip_api::*;
use cantrip_mechanics::{effects, monarch, triggers::YOUR_END_STEP};
use cantrip_oracle as oracle;

/// "At the beginning of your end step, if you're the monarch, each opponent loses 1 life and you gain 1 life." (CR 726.1)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_END_STEP,
        effects::each_opponent_loses_1_life_you_gain_1,
        "At the beginning of your end step, if you're the monarch, each opponent loses 1 life and you gain 1 life.",
    )
    .condition(monarch::you_are_the_monarch)],
    ..oracle::GARRULOUS_SYCOPHANT
};
