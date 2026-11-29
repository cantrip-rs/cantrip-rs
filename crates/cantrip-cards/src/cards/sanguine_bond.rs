use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOU_GAIN_LIFE, effects::target_opponent_loses_that_much_life, "Whenever you gain life, target opponent loses that much life.")
            .targets(&[targets::OPPONENT]),
    ],
    ..oracle::SANGUINE_BOND
};
